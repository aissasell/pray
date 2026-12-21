use std::time::SystemTime;

use chrono::{DateTime, LocalResult, NaiveDate, NaiveDateTime, NaiveTime, TimeZone};
use chrono_tz::Tz;

use crate::domain::prayer::{PrayerName, PrayerSchedule};

const OBLIGATORY_ORDER: [PrayerName; 5] = [
    PrayerName::Fajr,
    PrayerName::Dhuhr,
    PrayerName::Asr,
    PrayerName::Maghrib,
    PrayerName::Isha,
];

/// Next upcoming obligatory prayer relative to `now` in the schedule's timezone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NextPrayerInfo {
    /// Upcoming prayer occurs later today.
    Today {
        /// Obligatory prayer name.
        prayer: PrayerName,
        /// Human-readable countdown (e.g., `"in 1h 24m"`).
        countdown: String,
    },
    /// All prayers for today have passed; wraps around to tomorrow's Fajr.
    TomorrowFajr {
        /// Canonical `HH:MM` time of tomorrow's Fajr.
        time: String,
        /// Human-readable countdown (e.g., `"in 7h 12m"`).
        countdown: String,
    },
    /// All prayers for today have passed, but tomorrow's schedule could not be loaded.
    TomorrowUnavailable,
}

/// Complete view model passed into the terminal renderer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleView {
    /// Human-readable location label.
    pub location_label: String,
    /// Daily prayer schedule.
    pub schedule: PrayerSchedule,
    /// Optional next-prayer indicator (only populated when viewing today).
    pub next_prayer: Option<NextPrayerInfo>,
    /// `true` when prayer or location data came from a stale cache fallback.
    pub is_stale: bool,
}

/// Resolves an IANA timezone from the schedule, falling back to the location's timezone.
pub fn resolve_timezone(schedule_tz: &str, location_tz: Option<&str>) -> Option<Tz> {
    schedule_tz
        .parse::<Tz>()
        .ok()
        .or_else(|| location_tz.and_then(|tz| tz.parse::<Tz>().ok()))
}

/// Returns today's calendar date in `tz`.
pub fn local_today(now: SystemTime, tz: Tz) -> NaiveDate {
    DateTime::<chrono::Utc>::from(now)
        .with_timezone(&tz)
        .date_naive()
}

/// Returns `true` when viewing today in `tz` and today's Isha has already passed.
pub fn is_after_isha(
    schedule: &PrayerSchedule,
    requested_date: NaiveDate,
    now: SystemTime,
    tz: Tz,
) -> bool {
    let local_now = DateTime::<chrono::Utc>::from(now).with_timezone(&tz);
    if requested_date != local_now.date_naive() {
        return false;
    }
    let Some(isha_dt) = resolve_local_time(tz, requested_date, &schedule.times.isha) else {
        return false;
    };
    local_now >= isha_dt
}

/// Computes the next obligatory prayer and countdown for `requested_date`.
///
/// Returns `None` when `requested_date` is not today in `tz`.
pub fn compute_next_prayer(
    schedule: &PrayerSchedule,
    tomorrow_fajr: Option<&str>,
    requested_date: NaiveDate,
    now: SystemTime,
    tz: Tz,
) -> Option<NextPrayerInfo> {
    let local_now = DateTime::<chrono::Utc>::from(now).with_timezone(&tz);
    if requested_date != local_now.date_naive() {
        return None;
    }

    for prayer in OBLIGATORY_ORDER {
        let hhmm = schedule.times.obligatory(prayer);
        let Some(prayer_dt) = resolve_local_time(tz, requested_date, hhmm) else {
            continue;
        };
        if prayer_dt > local_now {
            let secs = prayer_dt.signed_duration_since(local_now).num_seconds();
            return Some(NextPrayerInfo::Today {
                prayer,
                countdown: format_countdown(secs),
            });
        }
    }

    let Some(tomorrow) = requested_date.succ_opt() else {
        return Some(NextPrayerInfo::TomorrowUnavailable);
    };
    match tomorrow_fajr.and_then(|fajr| resolve_local_time(tz, tomorrow, fajr).map(|dt| (fajr, dt)))
    {
        Some((fajr, dt)) => {
            let secs = dt.signed_duration_since(local_now).num_seconds();
            Some(NextPrayerInfo::TomorrowFajr {
                time: fajr.to_string(),
                countdown: format_countdown(secs),
            })
        }
        None => Some(NextPrayerInfo::TomorrowUnavailable),
    }
}

fn resolve_local_time(tz: Tz, date: NaiveDate, hhmm: &str) -> Option<DateTime<Tz>> {
    let time = NaiveTime::parse_from_str(hhmm, "%H:%M").ok()?;
    let naive = NaiveDateTime::new(date, time);
    match tz.from_local_datetime(&naive) {
        LocalResult::Single(dt) => Some(dt),
        LocalResult::Ambiguous(earliest, _) => Some(earliest),
        LocalResult::None => None,
    }
}

/// Formats a remaining duration in seconds per `spec.md` §7.4.
///
/// # Examples
///
/// ```
/// use pray::domain::schedule::format_countdown;
///
/// assert_eq!(format_countdown(5_040), "in 1h 24m");
/// assert_eq!(format_countdown(3_600), "in 1h");
/// assert_eq!(format_countdown(180), "in 3m");
/// assert_eq!(format_countdown(45), "in <1m");
/// ```
pub fn format_countdown(secs: i64) -> String {
    if secs < 60 {
        return "in <1m".to_string();
    }
    let total_mins = secs / 60;
    let hours = total_mins / 60;
    let mins = total_mins % 60;
    match (hours, mins) {
        (0, m) => format!("in {m}m"),
        (h, 0) => format!("in {h}h"),
        (h, m) => format!("in {h}h {m}m"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::options::JuristicSchool;
    use crate::domain::prayer::{DateInfo, HijriDate, PrayerTimes};

    fn sample_schedule(date: NaiveDate, tz: &str) -> PrayerSchedule {
        PrayerSchedule {
            date: DateInfo {
                gregorian: date,
                hijri: HijriDate {
                    day: "11".to_string(),
                    month_number: 7,
                    month_name_en: "Rajab".to_string(),
                    month_name_ar: None,
                    year: "1448".to_string(),
                    designation: "AH".to_string(),
                },
            },
            timezone: tz.to_string(),
            timezone_abbr: Some("CST".to_string()),
            times: PrayerTimes {
                fajr: "05:15".to_string(),
                sunrise: "06:45".to_string(),
                dhuhr: "11:42".to_string(),
                asr: "14:21".to_string(),
                maghrib: "16:39".to_string(),
                isha: "18:03".to_string(),
                imsak: Some("05:05".to_string()),
                sunset: Some("16:39".to_string()),
                midnight: Some("23:42".to_string()),
                first_third: Some("21:21".to_string()),
                last_third: Some("02:03".to_string()),
            },
            prohibited_times: None,
            method_label: "MWL".to_string(),
            school: JuristicSchool::Shafi,
        }
    }

    fn local_instant(tz: Tz, date: NaiveDate, h: u32, m: u32) -> SystemTime {
        let time = NaiveTime::from_hms_opt(h, m, 0).expect("valid time");
        let dt = tz
            .from_local_datetime(&NaiveDateTime::new(date, time))
            .earliest()
            .expect("valid instant");
        SystemTime::from(dt.with_timezone(&chrono::Utc))
    }

    #[test]
    fn picks_next_obligatory_prayer_skipping_sunrise() {
        let tz = chrono_tz::America::Chicago;
        let date = NaiveDate::from_ymd_opt(2026, 12, 20).expect("valid date");
        let sched = sample_schedule(date, "America/Chicago");

        // Between Fajr and Sunrise -> next obligatory prayer is Dhuhr.
        let now = local_instant(tz, date, 6, 0);
        assert_eq!(
            compute_next_prayer(&sched, None, date, now, tz),
            Some(NextPrayerInfo::Today {
                prayer: PrayerName::Dhuhr,
                countdown: "in 5h 42m".to_string(),
            })
        );
    }

    #[test]
    fn exact_prayer_minute_advances_to_next_prayer() {
        let tz = chrono_tz::America::Chicago;
        let date = NaiveDate::from_ymd_opt(2026, 12, 20).expect("valid date");
        let sched = sample_schedule(date, "America/Chicago");

        let now = local_instant(tz, date, 14, 21);
        assert_eq!(
            compute_next_prayer(&sched, None, date, now, tz),
            Some(NextPrayerInfo::Today {
                prayer: PrayerName::Maghrib,
                countdown: "in 2h 18m".to_string(),
            })
        );
    }

    #[test]
    fn wraps_around_to_tomorrow_fajr_after_isha() {
        let tz = chrono_tz::America::Chicago;
        let date = NaiveDate::from_ymd_opt(2026, 12, 20).expect("valid date");
        let sched = sample_schedule(date, "America/Chicago");
        let now = local_instant(tz, date, 20, 15);

        assert!(is_after_isha(&sched, date, now, tz));
        assert_eq!(
            compute_next_prayer(&sched, Some("05:16"), date, now, tz),
            Some(NextPrayerInfo::TomorrowFajr {
                time: "05:16".to_string(),
                countdown: "in 9h 1m".to_string(),
            })
        );
        assert_eq!(
            compute_next_prayer(&sched, None, date, now, tz),
            Some(NextPrayerInfo::TomorrowUnavailable)
        );
    }

    #[test]
    fn suppresses_next_prayer_for_other_dates() {
        let tz = chrono_tz::America::Chicago;
        let today = NaiveDate::from_ymd_opt(2026, 12, 20).expect("valid date");
        let tomorrow = NaiveDate::from_ymd_opt(2026, 12, 21).expect("valid date");
        let sched = sample_schedule(tomorrow, "America/Chicago");
        let now = local_instant(tz, today, 10, 0);

        assert_eq!(compute_next_prayer(&sched, None, tomorrow, now, tz), None);
        assert!(!is_after_isha(&sched, tomorrow, now, tz));
    }

    #[test]
    fn handles_dst_spring_forward_gap_and_fall_back_ambiguity() {
        let tz = chrono_tz::America::Chicago;
        // Spring forward: 2026-03-08 02:00-02:59 does not exist.
        let spring = NaiveDate::from_ymd_opt(2026, 3, 8).expect("valid date");
        assert!(resolve_local_time(tz, spring, "02:30").is_none());
        let mut spring_sched = sample_schedule(spring, "America/Chicago");
        spring_sched.times.fajr = "02:30".to_string(); // simulated impossible time
        let now = local_instant(tz, spring, 1, 30);
        // Skips invalid time safely and selects Dhuhr.
        assert_eq!(
            compute_next_prayer(&spring_sched, None, spring, now, tz),
            Some(NextPrayerInfo::Today {
                prayer: PrayerName::Dhuhr,
                countdown: "in 9h 12m".to_string(),
            })
        );

        // Fall back: 2026-11-01 01:30 occurs twice; chooses earliest occurrence.
        let fall = NaiveDate::from_ymd_opt(2026, 11, 1).expect("valid date");
        assert!(resolve_local_time(tz, fall, "01:30").is_some());
    }
}
