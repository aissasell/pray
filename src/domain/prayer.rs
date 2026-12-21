use std::fmt;

use chrono::{NaiveDate, NaiveTime};
use serde::{Deserialize, Serialize};

use crate::domain::options::{JuristicSchool, TimeFormat};

/// The five obligatory daily prayers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrayerName {
    /// Pre-dawn prayer.
    Fajr,
    /// Midday prayer.
    Dhuhr,
    /// Afternoon prayer.
    Asr,
    /// Sunset prayer.
    Maghrib,
    /// Night prayer.
    Isha,
}

impl fmt::Display for PrayerName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fajr => f.write_str("Fajr"),
            Self::Dhuhr => f.write_str("Dhuhr"),
            Self::Asr => f.write_str("Asr"),
            Self::Maghrib => f.write_str("Maghrib"),
            Self::Isha => f.write_str("Isha"),
        }
    }
}

/// Lunar Hijri calendar date metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HijriDate {
    /// Day of month (e.g., `"11"`).
    pub day: String,
    /// Month number (`1..=12`).
    pub month_number: u8,
    /// English month name (e.g., `"Rajab"`).
    pub month_name_en: String,
    /// Arabic month name.
    pub month_name_ar: Option<String>,
    /// Hijri year (e.g., `"1448"`).
    pub year: String,
    /// Calendar designation (e.g., `"AH"`).
    pub designation: String,
}

/// Paired Gregorian and Hijri date information for a schedule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DateInfo {
    /// Gregorian calendar date.
    pub gregorian: NaiveDate,
    /// Corresponding Hijri date.
    pub hijri: HijriDate,
}

/// Start and end bounds of a prohibited prayer window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeInterval {
    /// Start time in canonical `HH:MM`.
    pub start: String,
    /// End time in canonical `HH:MM`.
    pub end: String,
}

/// Intervals when voluntary prayer is prohibited (*Makruh* times).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProhibitedTimes {
    /// Window immediately after sunrise.
    pub sunrise: Option<TimeInterval>,
    /// Zenith (*Zawal*) window before Dhuhr.
    pub zawal: Option<TimeInterval>,
    /// Window immediately before sunset.
    pub sunset: Option<TimeInterval>,
}

/// Daily prayer and astronomical marker times in canonical `HH:MM`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrayerTimes {
    /// Fajr (obligatory).
    pub fajr: String,
    /// Sunrise marker (non-obligatory).
    pub sunrise: String,
    /// Dhuhr (obligatory).
    pub dhuhr: String,
    /// Asr (obligatory).
    pub asr: String,
    /// Maghrib (obligatory).
    pub maghrib: String,
    /// Isha (obligatory).
    pub isha: String,
    /// Imsak (auxiliary).
    pub imsak: Option<String>,
    /// Sunset marker (auxiliary).
    pub sunset: Option<String>,
    /// Islamic midnight (auxiliary).
    pub midnight: Option<String>,
    /// First third of the night (auxiliary).
    pub first_third: Option<String>,
    /// Last third / Qiyam (auxiliary).
    pub last_third: Option<String>,
}

impl PrayerTimes {
    /// Looks up the canonical `HH:MM` string for an obligatory prayer.
    pub fn obligatory(&self, name: PrayerName) -> &str {
        match name {
            PrayerName::Fajr => &self.fajr,
            PrayerName::Dhuhr => &self.dhuhr,
            PrayerName::Asr => &self.asr,
            PrayerName::Maghrib => &self.maghrib,
            PrayerName::Isha => &self.isha,
        }
    }
}

/// Canonical daily prayer schedule decoupled from upstream JSON wire keys.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrayerSchedule {
    /// Gregorian and Hijri dates.
    pub date: DateInfo,
    /// IANA timezone identifier (e.g., `"America/Chicago"`).
    pub timezone: String,
    /// Short timezone abbreviation if supplied (e.g., `"CST"`).
    pub timezone_abbr: Option<String>,
    /// Obligatory, sunrise, and optional auxiliary times.
    pub times: PrayerTimes,
    /// Optional prohibited prayer intervals.
    pub prohibited_times: Option<ProhibitedTimes>,
    /// Short display label for the calculation method (e.g., `"MWL"`).
    pub method_label: String,
    /// Juristic school used for Asr calculation.
    pub school: JuristicSchool,
}

/// Formats a canonical `HH:MM` time string according to [`TimeFormat`].
///
/// # Examples
///
/// ```
/// use pray::domain::options::TimeFormat;
/// use pray::domain::prayer::format_time;
///
/// assert_eq!(format_time("05:08", TimeFormat::H24), "05:08");
/// assert_eq!(format_time("05:08", TimeFormat::H12), " 5:08 AM");
/// assert_eq!(format_time("17:44", TimeFormat::H12), " 5:44 PM");
/// assert_eq!(format_time("00:15", TimeFormat::H12), "12:15 AM");
/// assert_eq!(format_time("12:00", TimeFormat::H12), "12:00 PM");
/// ```
pub fn format_time(hhmm: &str, format: TimeFormat) -> String {
    match format {
        TimeFormat::H24 => hhmm.to_string(),
        TimeFormat::H12 => {
            let Ok(time) = NaiveTime::parse_from_str(hhmm, "%H:%M") else {
                return hhmm.to_string();
            };
            format!("{:>8}", time.format("%-I:%M %p"))
        }
    }
}
