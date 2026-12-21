use chrono::{NaiveDate, NaiveTime};
use serde::Deserialize;

use crate::domain::options::{CalculationMethod, JuristicSchool};
use crate::domain::prayer::{
    DateInfo, HijriDate, PrayerSchedule, PrayerTimes, ProhibitedTimes, TimeInterval,
};
use crate::error::{redact_secrets, PrayError};

/// Top-level wire response envelope from `GET /api/v1/prayer-time/`.
#[derive(Debug, Deserialize)]
pub(crate) struct PrayerResponseDto {
    pub(crate) code: u16,
    #[allow(dead_code)]
    pub(crate) status: Option<String>,
    pub(crate) message: Option<String>,
    pub(crate) data: Option<PrayerDataDto>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct PrayerDataDto {
    pub(crate) times: TimesDto,
    pub(crate) date: DateDto,
    pub(crate) prohibited_times: Option<ProhibitedTimesDto>,
    pub(crate) timezone: TimezoneDto,
}

#[derive(Debug, Deserialize)]
pub(crate) struct TimesDto {
    #[serde(rename = "Fajr")]
    pub(crate) fajr: String,
    #[serde(rename = "Sunrise")]
    pub(crate) sunrise: String,
    #[serde(rename = "Dhuhr")]
    pub(crate) dhuhr: String,
    #[serde(rename = "Asr")]
    pub(crate) asr: String,
    #[serde(rename = "Sunset")]
    pub(crate) sunset: Option<String>,
    #[serde(rename = "Maghrib")]
    pub(crate) maghrib: String,
    #[serde(rename = "Isha")]
    pub(crate) isha: String,
    #[serde(rename = "Imsak")]
    pub(crate) imsak: Option<String>,
    #[serde(rename = "Midnight")]
    pub(crate) midnight: Option<String>,
    #[serde(rename = "Firstthird")]
    pub(crate) first_third: Option<String>,
    #[serde(rename = "Lastthird")]
    pub(crate) last_third: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct DateDto {
    pub(crate) hijri: HijriDto,
    pub(crate) gregorian: GregorianDto,
}

#[derive(Debug, Deserialize)]
pub(crate) struct HijriDto {
    pub(crate) day: String,
    pub(crate) month: HijriMonthDto,
    pub(crate) year: String,
    pub(crate) designation: Option<DesignationDto>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct HijriMonthDto {
    pub(crate) number: u8,
    pub(crate) en: String,
    pub(crate) ar: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct DesignationDto {
    pub(crate) abbreviated: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct GregorianDto {
    pub(crate) date: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ProhibitedTimesDto {
    pub(crate) sunrise: Option<IntervalDto>,
    /// Upstream wire key `noon` maps to domain `ProhibitedTimes::zawal`.
    pub(crate) noon: Option<IntervalDto>,
    pub(crate) sunset: Option<IntervalDto>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct IntervalDto {
    pub(crate) start: String,
    pub(crate) end: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct TimezoneDto {
    pub(crate) name: String,
    pub(crate) abbreviation: Option<String>,
}

/// Converts a verified IslamicAPI wire DTO into the canonical [`PrayerSchedule`].
pub(crate) fn into_domain(
    dto: PrayerResponseDto,
    method: CalculationMethod,
    school: JuristicSchool,
) -> Result<PrayerSchedule, PrayError> {
    if dto.code == 401 || dto.code == 403 {
        return Err(PrayError::Auth(
            "invalid or unauthorized IslamicAPI key; verify your key with `pray init` or ISLAMICAPI_KEY".to_string(),
        ));
    }
    if dto.code != 200 {
        let message = dto
            .message
            .map(|m| redact_secrets(&m))
            .unwrap_or_else(|| "upstream API returned a non-success status".to_string());
        return Err(PrayError::Api {
            status: dto.code,
            message,
        });
    }

    let data = dto
        .data
        .ok_or_else(|| PrayError::Parse("missing `data` object in prayer-time response".into()))?;

    let gregorian = NaiveDate::parse_from_str(data.date.gregorian.date.trim(), "%Y-%m-%d")
        .map_err(|err| PrayError::Parse(format!("invalid gregorian date in response: {err}")))?;

    let hijri = HijriDate {
        day: data.date.hijri.day,
        month_number: data.date.hijri.month.number,
        month_name_en: data.date.hijri.month.en,
        month_name_ar: data.date.hijri.month.ar,
        year: data.date.hijri.year,
        designation: data
            .date
            .hijri
            .designation
            .and_then(|d| d.abbreviated)
            .unwrap_or_else(|| "AH".to_string()),
    };

    let times = PrayerTimes {
        fajr: normalize_hhmm("Fajr", &data.times.fajr)?,
        sunrise: normalize_hhmm("Sunrise", &data.times.sunrise)?,
        dhuhr: normalize_hhmm("Dhuhr", &data.times.dhuhr)?,
        asr: normalize_hhmm("Asr", &data.times.asr)?,
        maghrib: normalize_hhmm("Maghrib", &data.times.maghrib)?,
        isha: normalize_hhmm("Isha", &data.times.isha)?,
        imsak: normalize_optional("Imsak", data.times.imsak.as_deref()),
        sunset: normalize_optional("Sunset", data.times.sunset.as_deref()),
        midnight: normalize_optional("Midnight", data.times.midnight.as_deref()),
        first_third: normalize_optional("Firstthird", data.times.first_third.as_deref()),
        last_third: normalize_optional("Lastthird", data.times.last_third.as_deref()),
    };

    let prohibited_times = data.prohibited_times.map(|p| ProhibitedTimes {
        sunrise: p.sunrise.and_then(convert_interval),
        zawal: p.noon.and_then(convert_interval),
        sunset: p.sunset.and_then(convert_interval),
    });

    Ok(PrayerSchedule {
        date: DateInfo { gregorian, hijri },
        timezone: data.timezone.name,
        timezone_abbr: data.timezone.abbreviation,
        times,
        prohibited_times,
        method_label: method.short_label(),
        school,
    })
}

fn convert_interval(dto: IntervalDto) -> Option<TimeInterval> {
    let start = normalize_hhmm("start", &dto.start).ok()?;
    let end = normalize_hhmm("end", &dto.end).ok()?;
    Some(TimeInterval { start, end })
}

fn normalize_optional(_field: &str, raw: Option<&str>) -> Option<String> {
    raw.and_then(|s| normalize_hhmm(_field, s).ok())
}

/// Strips optional trailing timezone annotations (e.g., `"05:15 (CST)"`) and validates `HH:MM`.
pub(crate) fn normalize_hhmm(field: &str, raw: &str) -> Result<String, PrayError> {
    let token = raw.split_whitespace().next().unwrap_or("");
    let time = NaiveTime::parse_from_str(token, "%H:%M")
        .map_err(|_| PrayError::Parse(format!("invalid time value for `{field}`: `{raw}`")))?;
    Ok(time.format("%H:%M").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE_2026_12_20: &str =
        include_str!("../../tests/fixtures/prayer_time_2026_12_20.json");
    const FIXTURE_2026_12_22: &str =
        include_str!("../../tests/fixtures/prayer_time_2026_12_22.json");

    #[test]
    fn parses_live_schema_fixture_and_maps_noon_to_zawal() {
        let dto: PrayerResponseDto = serde_json::from_str(FIXTURE_2026_12_20).expect("valid json");
        let schedule = into_domain(dto, CalculationMethod::Mwl, JuristicSchool::Shafi)
            .expect("domain mapping");

        assert_eq!(schedule.date.gregorian.to_string(), "2026-12-20");
        assert_eq!(schedule.date.hijri.day, "11");
        assert_eq!(schedule.date.hijri.month_name_en, "Rajab");
        assert_eq!(schedule.date.hijri.year, "1448");
        assert_eq!(schedule.timezone, "America/Chicago");
        assert_eq!(schedule.timezone_abbr.as_deref(), Some("CST"));
        assert_eq!(schedule.times.fajr, "05:15");
        assert_eq!(schedule.times.asr, "14:21");
        assert_eq!(schedule.times.imsak.as_deref(), Some("05:05"));
        assert_eq!(schedule.times.last_third.as_deref(), Some("02:03"));

        let prohibited = schedule.prohibited_times.expect("prohibited times");
        let zawal = prohibited.zawal.expect("zawal mapped from noon");
        assert_eq!(zawal.start, "11:32");
        assert_eq!(zawal.end, "11:42");
    }

    #[test]
    fn parses_hanafi_fixture() {
        let dto: PrayerResponseDto = serde_json::from_str(FIXTURE_2026_12_22).expect("valid json");
        let schedule = into_domain(dto, CalculationMethod::Isna, JuristicSchool::Hanafi)
            .expect("domain mapping");

        assert_eq!(schedule.method_label, "ISNA");
        assert_eq!(schedule.school, JuristicSchool::Hanafi);
        assert_eq!(schedule.times.asr, "15:02");
    }

    #[test]
    fn normalizes_time_with_timezone_suffix() {
        assert_eq!(normalize_hhmm("Fajr", "05:15 (BST)").expect("ok"), "05:15");
        assert!(normalize_hhmm("Fajr", "not-a-time").is_err());
    }

    #[test]
    fn maps_envelope_auth_error_without_leaking_key() {
        let raw = r#"{"code":401,"status":"error","message":"bad api_key=secret123"}"#;
        let dto: PrayerResponseDto = serde_json::from_str(raw).expect("valid json");
        let err = into_domain(dto, CalculationMethod::Mwl, JuristicSchool::Shafi)
            .expect_err("expected auth error");
        assert!(matches!(err, PrayError::Auth(_)));
        assert!(!err.to_string().contains("secret123"));
    }
}
