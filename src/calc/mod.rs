pub mod hijri;
pub mod methods;
pub mod solar;

use chrono::{DateTime, Duration, NaiveDate, Timelike, Utc};
use chrono_tz::Tz;

use crate::calc::methods::{MethodParams, MidnightMode, TwilightSpec};
use crate::calc::solar::{
    add_hours, asr_altitude_deg, hour_angle_hours, local_noon, solar_position, solar_transit_utc,
};
use crate::domain::location::Coordinates;
use crate::domain::options::{CalculationMethod, HighLatitudeRule, JuristicSchool, PrayerTune};
use crate::domain::prayer::{
    DateInfo, HijriDate, PrayerSchedule, PrayerTimes, ProhibitedTimes, TimeInterval,
};

/// Standard atmospheric refraction + solar semi-diameter horizon depression.
const SUNRISE_ALTITUDE_DEG: f64 = -0.8333;

/// Latitude threshold above which proactive high-latitude capping applies.
const HIGH_LATITUDE_THRESHOLD_DEG: f64 = 48.0;

/// Options controlling offline prayer-time calculation.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CalcOptions {
    /// Astronomical calculation method.
    pub method: CalculationMethod,
    /// Juristic school (*Madhhab*) governing Asr shadow length.
    pub school: JuristicSchool,
    /// High-latitude twilight adjustment rule.
    pub high_lat: HighLatitudeRule,
    /// Hijri date day shift (`-2..=+2`).
    pub hijri_shift: i8,
    /// Per-prayer minute offsets (`-60..=60`).
    pub tune: PrayerTune,
}

/// Calculates a complete daily [`PrayerSchedule`] locally without network access.
///
/// # Examples
///
/// ```
/// use chrono::NaiveDate;
/// use pray::calc::{calculate_schedule, CalcOptions};
/// use pray::domain::location::Coordinates;
///
/// let coords = Coordinates::new(33.965225, -86.032211).expect("valid coords");
/// let date = NaiveDate::from_ymd_opt(2026, 12, 20).expect("valid date");
/// let sched = calculate_schedule(coords, date, chrono_tz::America::Chicago, &CalcOptions::default());
/// assert_eq!(sched.times.dhuhr, "11:42");
/// assert_eq!(sched.date.hijri.month_name_en, "Rajab");
/// ```
pub fn calculate_schedule(
    coords: Coordinates,
    date: NaiveDate,
    tz: Tz,
    opts: &CalcOptions,
) -> PrayerSchedule {
    calculate_schedule_with_hijri(coords, date, tz, opts, None)
}

/// Calculates a complete daily [`PrayerSchedule`] locally, optionally overriding the
/// Hijri date (for example, with an AlAdhan moonsighting-adjusted calendar entry).
///
/// When `hijri_override` is supplied, it also drives the `Makkah` Ramadan check
/// (`month_number == 9` switches Isha from `+90m` to `+120m` after Maghrib).
pub fn calculate_schedule_with_hijri(
    coords: Coordinates,
    date: NaiveDate,
    tz: Tz,
    opts: &CalcOptions,
    hijri_override: Option<HijriDate>,
) -> PrayerSchedule {
    let params = MethodParams::for_method(opts.method);
    let hijri = hijri_override.unwrap_or_else(|| hijri::gregorian_to_hijri(date, opts.hijri_shift));
    let lat = coords.lat();
    let lon = coords.lon();

    let (noon_local, _) = local_noon(date, tz);
    let transit_utc = solar_transit_utc(date, lon, tz);

    let sunrise_raw = solve_solar_event(transit_utc, -6.0, lat, SUNRISE_ALTITUDE_DEG, true)
        .unwrap_or_else(|| add_hours(transit_utc, -6.0));
    let sunset_raw = solve_solar_event(transit_utc, 6.0, lat, SUNRISE_ALTITUDE_DEG, false)
        .unwrap_or_else(|| add_hours(transit_utc, 6.0));

    let next_date = date.succ_opt().unwrap_or(date);
    let next_transit_utc = solar_transit_utc(next_date, lon, tz);
    let next_sunrise_raw =
        solve_solar_event(next_transit_utc, -6.0, lat, SUNRISE_ALTITUDE_DEG, true)
            .unwrap_or_else(|| add_hours(next_transit_utc, -6.0));

    let night_secs = next_sunrise_raw
        .signed_duration_since(sunset_raw)
        .num_seconds()
        .max(0);

    let fajr_raw = compute_fajr_utc(
        transit_utc,
        sunrise_raw,
        lat,
        params.fajr_angle,
        night_secs,
        opts.high_lat,
    );

    let dhuhr_raw = transit_utc + Duration::minutes(params.dhuhr_offset_mins);

    let asr_raw = solve_asr_event(transit_utc, lat, opts.school.shadow_factor())
        .unwrap_or_else(|| add_hours(transit_utc, 3.0));

    let maghrib_raw = match params.maghrib {
        TwilightSpec::MinutesAfterSunset(mins) => sunset_raw + Duration::minutes(mins),
        TwilightSpec::Angle(angle) => compute_evening_twilight_utc(
            transit_utc,
            sunset_raw,
            lat,
            angle,
            night_secs,
            opts.high_lat,
        ),
    };

    let isha_spec = match (params.isha_ramadan_mins, hijri.month_number) {
        (Some(ramadan_mins), 9) => TwilightSpec::MinutesAfterSunset(ramadan_mins),
        _ => params.isha,
    };
    let isha_raw = match isha_spec {
        TwilightSpec::MinutesAfterSunset(mins) => maghrib_raw + Duration::minutes(mins),
        TwilightSpec::Angle(angle) => compute_evening_twilight_utc(
            transit_utc,
            sunset_raw,
            lat,
            angle,
            night_secs,
            opts.high_lat,
        ),
    };

    // Apply user minute offsets.
    let fajr = fajr_raw + Duration::minutes(i64::from(opts.tune.fajr));
    let sunrise = sunrise_raw + Duration::minutes(i64::from(opts.tune.sunrise));
    let dhuhr = dhuhr_raw + Duration::minutes(i64::from(opts.tune.dhuhr));
    let asr = asr_raw + Duration::minutes(i64::from(opts.tune.asr));
    let maghrib = maghrib_raw + Duration::minutes(i64::from(opts.tune.maghrib));
    let isha = isha_raw + Duration::minutes(i64::from(opts.tune.isha));

    // Auxiliary times.
    let imsak = fajr - Duration::minutes(10);
    let night_end = match params.midnight_mode {
        MidnightMode::Standard => next_sunrise_raw,
        MidnightMode::Jafari => {
            let next_night_secs = night_secs;
            compute_fajr_utc(
                next_transit_utc,
                next_sunrise_raw,
                lat,
                params.fajr_angle,
                next_night_secs,
                opts.high_lat,
            )
        }
    };
    let full_night_secs = night_end
        .signed_duration_since(sunset_raw)
        .num_seconds()
        .max(0);
    let midnight = sunset_raw + Duration::seconds(full_night_secs / 2);
    let first_third = sunset_raw + Duration::seconds(full_night_secs / 3);
    let last_third = sunset_raw + Duration::seconds((full_night_secs * 2) / 3);

    // Prohibited windows (Makruh times).
    let prohibited_sunrise_end = sunrise + Duration::minutes(15);
    let prohibited_zawal_start = dhuhr - Duration::minutes(10);
    let prohibited_sunset_start = sunset_raw - Duration::minutes(15);

    let tz_abbr = noon_local.format("%Z").to_string();

    PrayerSchedule {
        date: DateInfo {
            gregorian: date,
            hijri,
        },
        timezone: tz.name().to_string(),
        timezone_abbr: if tz_abbr.is_empty() {
            None
        } else {
            Some(tz_abbr)
        },
        times: PrayerTimes {
            fajr: fmt_hhmm(fajr, tz),
            sunrise: fmt_hhmm(sunrise, tz),
            dhuhr: fmt_hhmm(dhuhr, tz),
            asr: fmt_hhmm(asr, tz),
            maghrib: fmt_hhmm(maghrib, tz),
            isha: fmt_hhmm(isha, tz),
            imsak: Some(fmt_hhmm(imsak, tz)),
            sunset: Some(fmt_hhmm(sunset_raw, tz)),
            midnight: Some(fmt_hhmm(midnight, tz)),
            first_third: Some(fmt_hhmm(first_third, tz)),
            last_third: Some(fmt_hhmm(last_third, tz)),
        },
        prohibited_times: Some(ProhibitedTimes {
            sunrise: Some(TimeInterval {
                start: fmt_hhmm(sunrise, tz),
                end: fmt_hhmm(prohibited_sunrise_end, tz),
            }),
            zawal: Some(TimeInterval {
                start: fmt_hhmm(prohibited_zawal_start, tz),
                end: fmt_hhmm(dhuhr, tz),
            }),
            sunset: Some(TimeInterval {
                start: fmt_hhmm(prohibited_sunset_start, tz),
                end: fmt_hhmm(sunset_raw, tz),
            }),
        }),
        method_label: opts.method.short_label().to_string(),
        school: opts.school,
    }
}

fn solve_solar_event(
    transit_utc: DateTime<Utc>,
    initial_offset_hours: f64,
    lat_deg: f64,
    altitude_deg: f64,
    before_noon: bool,
) -> Option<DateTime<Utc>> {
    let sign = if before_noon { -1.0 } else { 1.0 };
    let mut estimate = add_hours(transit_utc, initial_offset_hours);

    for _ in 0..2 {
        let pos = solar_position(estimate);
        let h = hour_angle_hours(lat_deg, pos.declination_deg, altitude_deg)?;
        let transit_pos = solar_position(transit_utc);
        let refined_transit = add_hours(transit_utc, transit_pos.eqt_hours - pos.eqt_hours);
        estimate = add_hours(refined_transit, sign * h);
    }

    Some(estimate)
}

fn solve_asr_event(
    transit_utc: DateTime<Utc>,
    lat_deg: f64,
    shadow_factor: f64,
) -> Option<DateTime<Utc>> {
    let mut estimate = add_hours(transit_utc, 3.0);

    for _ in 0..2 {
        let pos = solar_position(estimate);
        let alt = asr_altitude_deg(lat_deg, pos.declination_deg, shadow_factor);
        let h = hour_angle_hours(lat_deg, pos.declination_deg, alt)?;
        let transit_pos = solar_position(transit_utc);
        let refined_transit = add_hours(transit_utc, transit_pos.eqt_hours - pos.eqt_hours);
        estimate = add_hours(refined_transit, h);
    }

    Some(estimate)
}

fn night_portion(angle_deg: f64, rule: HighLatitudeRule) -> f64 {
    match rule {
        HighLatitudeRule::AngleBased => angle_deg / 60.0,
        HighLatitudeRule::MiddleOfNight => 0.5,
        HighLatitudeRule::OneSeventh => 1.0 / 7.0,
        HighLatitudeRule::None => 0.5,
    }
}

fn compute_fajr_utc(
    transit_utc: DateTime<Utc>,
    sunrise_utc: DateTime<Utc>,
    lat_deg: f64,
    fajr_angle: f64,
    night_secs: i64,
    rule: HighLatitudeRule,
) -> DateTime<Utc> {
    let portion = night_portion(fajr_angle, rule);
    let max_offset = Duration::seconds((night_secs as f64 * portion).round() as i64);
    let fallback = sunrise_utc - max_offset;

    match solve_solar_event(transit_utc, -7.5, lat_deg, -fajr_angle, true) {
        Some(raw) => {
            if rule != HighLatitudeRule::None
                && lat_deg.abs() > HIGH_LATITUDE_THRESHOLD_DEG
                && raw < fallback
            {
                fallback
            } else {
                raw
            }
        }
        None => fallback,
    }
}

fn compute_evening_twilight_utc(
    transit_utc: DateTime<Utc>,
    sunset_utc: DateTime<Utc>,
    lat_deg: f64,
    angle: f64,
    night_secs: i64,
    rule: HighLatitudeRule,
) -> DateTime<Utc> {
    let portion = night_portion(angle, rule);
    let max_offset = Duration::seconds((night_secs as f64 * portion).round() as i64);
    let fallback = sunset_utc + max_offset;

    match solve_solar_event(transit_utc, 7.5, lat_deg, -angle, false) {
        Some(raw) => {
            if rule != HighLatitudeRule::None
                && lat_deg.abs() > HIGH_LATITUDE_THRESHOLD_DEG
                && raw > fallback
            {
                fallback
            } else {
                raw
            }
        }
        None => fallback,
    }
}

fn fmt_hhmm(dt: DateTime<Utc>, tz: Tz) -> String {
    let local = (dt + Duration::seconds(30)).with_timezone(&tz);
    format!("{:02}:{:02}", local.hour(), local.minute())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveTime;

    fn mins_of_day(hhmm: &str) -> i32 {
        let t = NaiveTime::parse_from_str(hhmm, "%H:%M").expect("valid HH:MM");
        (t.hour() * 60 + t.minute()) as i32
    }

    fn circular_diff_mins(a: &str, b: &str) -> i32 {
        let diff = (mins_of_day(a) - mins_of_day(b)).abs();
        diff.min(1440 - diff)
    }

    #[test]
    fn matches_verified_fixture_2026_12_20_mwl_shafi() {
        let coords = Coordinates::new(33.965224585299964, -86.03221104493531).expect("coords");
        let date = NaiveDate::from_ymd_opt(2026, 12, 20).expect("date");
        let sched = calculate_schedule(
            coords,
            date,
            chrono_tz::America::Chicago,
            &CalcOptions {
                method: CalculationMethod::Mwl,
                school: JuristicSchool::Shafi,
                ..CalcOptions::default()
            },
        );

        assert!(
            circular_diff_mins(&sched.times.fajr, "05:15") <= 1,
            "fajr={}",
            sched.times.fajr
        );
        assert!(
            circular_diff_mins(&sched.times.sunrise, "06:45") <= 1,
            "sunrise={}",
            sched.times.sunrise
        );
        assert!(
            circular_diff_mins(&sched.times.dhuhr, "11:42") <= 1,
            "dhuhr={}",
            sched.times.dhuhr
        );
        assert!(
            circular_diff_mins(&sched.times.asr, "14:21") <= 1,
            "asr={}",
            sched.times.asr
        );
        assert!(
            circular_diff_mins(&sched.times.maghrib, "16:39") <= 1,
            "maghrib={}",
            sched.times.maghrib
        );
        assert!(
            circular_diff_mins(&sched.times.isha, "18:03") <= 1,
            "isha={}",
            sched.times.isha
        );

        assert!(circular_diff_mins(sched.times.imsak.as_deref().expect("imsak"), "05:05") <= 1);
        assert!(circular_diff_mins(sched.times.sunset.as_deref().expect("sunset"), "16:39") <= 1);
        assert!(
            circular_diff_mins(sched.times.midnight.as_deref().expect("midnight"), "23:42") <= 1
        );
        assert!(
            circular_diff_mins(
                sched.times.first_third.as_deref().expect("first_third"),
                "21:21"
            ) <= 1
        );
        assert!(
            circular_diff_mins(
                sched.times.last_third.as_deref().expect("last_third"),
                "02:03"
            ) <= 1
        );

        let p = sched.prohibited_times.as_ref().expect("prohibited");
        let sr = p.sunrise.as_ref().expect("sr");
        let zw = p.zawal.as_ref().expect("zw");
        let ss = p.sunset.as_ref().expect("ss");
        assert!(circular_diff_mins(&sr.start, "06:45") <= 1);
        assert!(circular_diff_mins(&sr.end, "07:00") <= 1);
        assert!(circular_diff_mins(&zw.start, "11:32") <= 1);
        assert!(circular_diff_mins(&zw.end, "11:42") <= 1);
        assert!(circular_diff_mins(&ss.start, "16:24") <= 1);
        assert!(circular_diff_mins(&ss.end, "16:39") <= 1);

        assert_eq!(sched.date.hijri.day, "11");
        assert_eq!(sched.date.hijri.month_name_en, "Rajab");
        assert_eq!(sched.date.hijri.year, "1448");
        assert_eq!(sched.timezone, "America/Chicago");
        assert_eq!(sched.timezone_abbr.as_deref(), Some("CST"));
    }

    #[test]
    fn matches_verified_fixture_2026_12_22_isna_hanafi() {
        let coords = Coordinates::new(33.965224585299964, -86.03221104493531).expect("coords");
        let date = NaiveDate::from_ymd_opt(2026, 12, 22).expect("date");
        let sched = calculate_schedule(
            coords,
            date,
            chrono_tz::America::Chicago,
            &CalcOptions {
                method: CalculationMethod::Isna,
                school: JuristicSchool::Hanafi,
                ..CalcOptions::default()
            },
        );

        assert!(
            circular_diff_mins(&sched.times.fajr, "05:32") <= 1,
            "fajr={}",
            sched.times.fajr
        );
        assert!(
            circular_diff_mins(&sched.times.sunrise, "06:46") <= 1,
            "sunrise={}",
            sched.times.sunrise
        );
        assert!(
            circular_diff_mins(&sched.times.dhuhr, "11:43") <= 1,
            "dhuhr={}",
            sched.times.dhuhr
        );
        assert!(
            circular_diff_mins(&sched.times.asr, "15:02") <= 1,
            "asr={}",
            sched.times.asr
        );
        assert!(
            circular_diff_mins(&sched.times.maghrib, "16:40") <= 1,
            "maghrib={}",
            sched.times.maghrib
        );
        assert!(
            circular_diff_mins(&sched.times.isha, "17:54") <= 1,
            "isha={}",
            sched.times.isha
        );
        assert_eq!(sched.date.hijri.day, "13");
        assert_eq!(sched.date.hijri.month_name_en, "Rajab");
        assert_eq!(sched.date.hijri.year, "1448");
    }

    #[test]
    fn all_23_methods_produce_ordered_times() {
        let coords = Coordinates::new(21.4225, 39.8262).expect("makkah");
        let date = NaiveDate::from_ymd_opt(2026, 5, 15).expect("date");

        for method in CalculationMethod::ALL {
            let sched = calculate_schedule(
                coords,
                date,
                chrono_tz::Asia::Riyadh,
                &CalcOptions {
                    method,
                    ..CalcOptions::default()
                },
            );
            let f = mins_of_day(&sched.times.fajr);
            let sr = mins_of_day(&sched.times.sunrise);
            let d = mins_of_day(&sched.times.dhuhr);
            let a = mins_of_day(&sched.times.asr);
            let m = mins_of_day(&sched.times.maghrib);
            let i = mins_of_day(&sched.times.isha);
            assert!(
                f < sr && sr < d && d < a && a < m && m < i,
                "method {} produced out-of-order times: {} < {} < {} < {} < {} < {}",
                method.slug(),
                sched.times.fajr,
                sched.times.sunrise,
                sched.times.dhuhr,
                sched.times.asr,
                sched.times.maghrib,
                sched.times.isha
            );
        }
    }

    #[test]
    fn makkah_uses_120m_in_ramadan_and_90m_outside() {
        let coords = Coordinates::new(21.4225, 39.8262).expect("makkah");
        let opts = CalcOptions {
            method: CalculationMethod::Makkah,
            ..CalcOptions::default()
        };

        // 2026-03-01 falls in Ramadan 1447 AH.
        let ramadan = NaiveDate::from_ymd_opt(2026, 3, 1).expect("date");
        let s_ramadan = calculate_schedule(coords, ramadan, chrono_tz::Asia::Riyadh, &opts);
        assert_eq!(s_ramadan.date.hijri.month_number, 9);
        assert_eq!(
            circular_diff_mins(&s_ramadan.times.isha, &s_ramadan.times.maghrib),
            120
        );

        let non_ramadan = NaiveDate::from_ymd_opt(2026, 12, 20).expect("date");
        let s_non = calculate_schedule(coords, non_ramadan, chrono_tz::Asia::Riyadh, &opts);
        assert_ne!(s_non.date.hijri.month_number, 9);
        assert_eq!(
            circular_diff_mins(&s_non.times.isha, &s_non.times.maghrib),
            90
        );
    }

    #[test]
    fn high_latitude_summer_solstice_rules_succeed() {
        let oslo = Coordinates::new(59.9139, 10.7522).expect("oslo");
        let reykjavik = Coordinates::new(64.1466, -21.9426).expect("reykjavik");
        let solstice = NaiveDate::from_ymd_opt(2026, 6, 21).expect("date");

        for (coords, tz) in [
            (oslo, chrono_tz::Europe::Oslo),
            (reykjavik, chrono_tz::Atlantic::Reykjavik),
        ] {
            for rule in [
                HighLatitudeRule::AngleBased,
                HighLatitudeRule::MiddleOfNight,
                HighLatitudeRule::OneSeventh,
                HighLatitudeRule::None,
            ] {
                let sched = calculate_schedule(
                    coords,
                    solstice,
                    tz,
                    &CalcOptions {
                        method: CalculationMethod::Mwl,
                        high_lat: rule,
                        ..CalcOptions::default()
                    },
                );
                assert_eq!(sched.times.fajr.len(), 5);
                assert_eq!(sched.times.isha.len(), 5);
            }
        }
    }

    #[test]
    fn handles_dst_transitions_and_date_line_timezone() {
        let coords = Coordinates::new(33.965225, -86.032211).expect("gadsden");
        let spring = NaiveDate::from_ymd_opt(2026, 3, 8).expect("spring");
        let s_spring = calculate_schedule(
            coords,
            spring,
            chrono_tz::America::Chicago,
            &CalcOptions::default(),
        );
        // On spring-forward day, Fajr is in CST (~04:50) and Dhuhr is in CDT (~12:55).
        assert!(mins_of_day(&s_spring.times.fajr) < 6 * 60);
        assert!(mins_of_day(&s_spring.times.dhuhr) > 12 * 60);

        let fall = NaiveDate::from_ymd_opt(2026, 11, 1).expect("fall");
        let s_fall = calculate_schedule(
            coords,
            fall,
            chrono_tz::America::Chicago,
            &CalcOptions::default(),
        );
        assert!(mins_of_day(&s_fall.times.dhuhr) < 12 * 60);

        // Pacific/Kiritimati (UTC+14, lon -157.4°).
        let kiritimati = Coordinates::new(1.8721, -157.4278).expect("kiritimati");
        let date = NaiveDate::from_ymd_opt(2026, 6, 21).expect("date");
        let s_ki = calculate_schedule(
            kiritimati,
            date,
            chrono_tz::Pacific::Kiritimati,
            &CalcOptions::default(),
        );
        let dhuhr = mins_of_day(&s_ki.times.dhuhr);
        assert!(
            (12 * 60..=13 * 60).contains(&dhuhr),
            "expected midday dhuhr on Kiritimati, got {}",
            s_ki.times.dhuhr
        );
    }

    #[test]
    fn applies_tune_offsets() {
        let coords = Coordinates::new(33.965225, -86.032211).expect("gadsden");
        let date = NaiveDate::from_ymd_opt(2026, 12, 20).expect("date");
        let base = calculate_schedule(
            coords,
            date,
            chrono_tz::America::Chicago,
            &CalcOptions::default(),
        );
        let tuned = calculate_schedule(
            coords,
            date,
            chrono_tz::America::Chicago,
            &CalcOptions {
                tune: PrayerTune {
                    fajr: -5,
                    dhuhr: 10,
                    ..PrayerTune::default()
                },
                ..CalcOptions::default()
            },
        );
        assert_eq!(
            mins_of_day(&tuned.times.fajr) - mins_of_day(&base.times.fajr),
            -5
        );
        assert_eq!(
            mins_of_day(&tuned.times.dhuhr) - mins_of_day(&base.times.dhuhr),
            10
        );
    }
}
