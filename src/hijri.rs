use std::collections::BTreeMap;

use chrono::{Datelike, NaiveDate};
use serde::Deserialize;

use crate::cache::{hijri_cache_key, CacheLookup, CacheStore, HIJRI_TTL_SECS};
use crate::calc::hijri::gregorian_to_hijri;
use crate::clock::Clock;
use crate::domain::options::HijriSource;
use crate::domain::prayer::HijriDate;
use crate::error::PrayError;
use crate::http::HttpClient;

/// Keyless AlAdhan Gregorian-to-Hijri monthly calendar endpoint base URL.
pub const ALADHAN_GTOH_CALENDAR_BASE_URL: &str = "https://api.aladhan.com/v1/gToHCalendar";

/// Mapping from Gregorian day of month (`1..=31`) to [`HijriDate`].
pub type HijriMonthMap = BTreeMap<u32, HijriDate>;

/// Lookup seam fetching an entire Gregorian month's Hijri calendar entries.
pub trait HijriCalendarLookup {
    /// Fetches Hijri dates keyed by Gregorian day (`1..=31`) for `(year, month)`.
    fn fetch_month(&self, year: i32, month: u32) -> Result<HijriMonthMap, PrayError>;
}

/// [`HijriCalendarLookup`] adapter backed by AlAdhan's `gToHCalendar` endpoint.
pub struct AladhanHijriLookup<'a, H: HttpClient> {
    http: &'a H,
}

impl<'a, H: HttpClient> AladhanHijriLookup<'a, H> {
    /// Creates a new [`AladhanHijriLookup`].
    pub fn new(http: &'a H) -> Self {
        Self { http }
    }
}

#[derive(Debug, Deserialize)]
struct AladhanCalendarResponse {
    data: Vec<AladhanCalendarDay>,
}

#[derive(Debug, Deserialize)]
struct AladhanCalendarDay {
    hijri: AladhanHijriDto,
    gregorian: AladhanGregorianDto,
}

#[derive(Debug, Deserialize)]
struct AladhanGregorianDto {
    day: String,
}

#[derive(Debug, Deserialize)]
struct AladhanHijriDto {
    day: String,
    month: AladhanHijriMonthDto,
    year: String,
    designation: Option<AladhanDesignationDto>,
}

#[derive(Debug, Deserialize)]
struct AladhanHijriMonthDto {
    number: u8,
    en: String,
    ar: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AladhanDesignationDto {
    abbreviated: Option<String>,
}

impl<H: HttpClient> HijriCalendarLookup for AladhanHijriLookup<'_, H> {
    fn fetch_month(&self, year: i32, month: u32) -> Result<HijriMonthMap, PrayError> {
        let url = format!("{ALADHAN_GTOH_CALENDAR_BASE_URL}/{month}/{year}");
        let body = self.http.get_json(&url, &[])?;

        let parsed: AladhanCalendarResponse = serde_json::from_str(&body)
            .map_err(|err| PrayError::Parse(format!("invalid AlAdhan calendar JSON: {err}")))?;

        if parsed.data.is_empty() {
            return Err(PrayError::Parse(
                "AlAdhan gToHCalendar response contained no days".to_string(),
            ));
        }

        let mut map = HijriMonthMap::new();
        for entry in parsed.data {
            let greg_day: u32 = entry.gregorian.day.trim().parse().map_err(|_| {
                PrayError::Parse(format!(
                    "invalid Gregorian day `{}` in AlAdhan calendar response",
                    entry.gregorian.day
                ))
            })?;
            let normalized_day = normalize_day(&entry.hijri.day);
            let designation = entry
                .hijri
                .designation
                .and_then(|d| d.abbreviated)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "AH".to_string());

            map.insert(
                greg_day,
                HijriDate {
                    day: normalized_day,
                    month_number: entry.hijri.month.number,
                    month_name_en: entry.hijri.month.en.trim().to_string(),
                    month_name_ar: entry
                        .hijri
                        .month
                        .ar
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty()),
                    year: entry.hijri.year.trim().to_string(),
                    designation,
                },
            );
        }

        Ok(map)
    }
}

fn normalize_day(raw: &str) -> String {
    let trimmed = raw.trim();
    match trimmed.parse::<u32>() {
        Ok(num) => num.to_string(),
        Err(_) => trimmed.to_string(),
    }
}

/// Outcome of resolving a [`HijriDate`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedHijri {
    /// Resolved Hijri date.
    pub date: HijriDate,
    /// `true` when returned from a stale cached AlAdhan month while offline.
    pub is_stale: bool,
}

/// Resolves a Gregorian date to a [`HijriDate`] via AlAdhan's 30-day cached monthly
/// calendar with automatic offline fallback to local tabular calculation + `hijri_shift`.
pub struct HijriResolver<'a, L: HijriCalendarLookup, C: CacheStore, K: Clock> {
    lookup: &'a L,
    cache: &'a C,
    clock: &'a K,
}

impl<'a, L: HijriCalendarLookup, C: CacheStore, K: Clock> HijriResolver<'a, L, C, K> {
    /// Creates a new [`HijriResolver`].
    pub fn new(lookup: &'a L, cache: &'a C, clock: &'a K) -> Self {
        Self {
            lookup,
            cache,
            clock,
        }
    }

    /// Resolves the Hijri date for `date`.
    ///
    /// - When `cli_shift_override` is `true` or `source == HijriSource::Local`, computes
    ///   locally with `offline_shift` (zero HTTP calls).
    /// - Otherwise checks the 30-day monthly cache (`hijri/YYYY-MM.json`).
    /// - When `allow_network` is `false` (e.g., `--oneline`), skips live HTTP calls and
    ///   falls back to stale cache or local calculation.
    /// - On any live lookup failure, falls back to stale cache if available, otherwise
    ///   local calculation with `offline_shift`.
    pub fn resolve(
        &self,
        date: NaiveDate,
        source: HijriSource,
        cli_shift_override: bool,
        offline_shift: i8,
        no_cache: bool,
        allow_network: bool,
    ) -> ResolvedHijri {
        if cli_shift_override || source == HijriSource::Local {
            return ResolvedHijri {
                date: gregorian_to_hijri(date, offline_shift),
                is_stale: false,
            };
        }

        let key = hijri_cache_key(date.year(), date.month());
        let now = self.clock.unix_secs();

        let stale_day = if no_cache {
            None
        } else {
            match self.cache.get::<HijriMonthMap>(&key, now) {
                CacheLookup::Fresh(map) => {
                    if let Some(day) = map.get(&date.day()) {
                        return ResolvedHijri {
                            date: day.clone(),
                            is_stale: false,
                        };
                    }
                    None
                }
                CacheLookup::Stale(map) => map.get(&date.day()).cloned(),
                CacheLookup::Miss => None,
            }
        };

        if !allow_network {
            return match stale_day {
                Some(day) => ResolvedHijri {
                    date: day,
                    is_stale: true,
                },
                None => ResolvedHijri {
                    date: gregorian_to_hijri(date, offline_shift),
                    is_stale: false,
                },
            };
        }

        match self.lookup.fetch_month(date.year(), date.month()) {
            Ok(map) => {
                let _ = self.cache.put(&key, &map, HIJRI_TTL_SECS, now);
                match map.get(&date.day()) {
                    Some(day) => ResolvedHijri {
                        date: day.clone(),
                        is_stale: false,
                    },
                    None => ResolvedHijri {
                        date: gregorian_to_hijri(date, offline_shift),
                        is_stale: false,
                    },
                }
            }
            Err(_) => match stale_day {
                Some(day) => ResolvedHijri {
                    date: day,
                    is_stale: true,
                },
                None => ResolvedHijri {
                    date: gregorian_to_hijri(date, offline_shift),
                    is_stale: false,
                },
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cache::FsCacheStore;
    use std::cell::Cell;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    use tempfile::TempDir;

    const SAMPLE_CALENDAR_JSON: &str = r#"{
        "code": 200,
        "status": "OK",
        "data": [
            {
                "hijri": {
                    "day": "01",
                    "month": { "number": 7, "en": "Rajab", "ar": "رَجَب" },
                    "year": "1448",
                    "designation": { "abbreviated": "AH" }
                },
                "gregorian": { "day": "10" }
            },
            {
                "hijri": {
                    "day": "11",
                    "month": { "number": 7, "en": "Rajab", "ar": "رَجَب" },
                    "year": "1448",
                    "designation": { "abbreviated": "AH" }
                },
                "gregorian": { "day": "20" }
            }
        ]
    }"#;

    struct StubHttp {
        response: Result<String, PrayError>,
        calls: Cell<usize>,
    }

    impl StubHttp {
        fn ok(body: &str) -> Self {
            Self {
                response: Ok(body.to_string()),
                calls: Cell::new(0),
            }
        }

        fn err(msg: &str) -> Self {
            Self {
                response: Err(PrayError::Network(msg.to_string())),
                calls: Cell::new(0),
            }
        }
    }

    impl HttpClient for StubHttp {
        fn get_json(&self, _url: &str, _query: &[(&str, &str)]) -> Result<String, PrayError> {
            self.calls.set(self.calls.get() + 1);
            match &self.response {
                Ok(s) => Ok(s.clone()),
                Err(e) => Err(PrayError::Network(e.to_string())),
            }
        }
    }

    struct FixedClock(Cell<u64>);
    impl Clock for FixedClock {
        fn now(&self) -> SystemTime {
            UNIX_EPOCH + Duration::from_secs(self.0.get())
        }
    }

    #[test]
    fn parses_aladhan_calendar_and_normalizes_leading_zero_days() {
        let http = StubHttp::ok(SAMPLE_CALENDAR_JSON);
        let lookup = AladhanHijriLookup::new(&http);
        let map = lookup.fetch_month(2026, 12).expect("valid calendar");
        assert_eq!(map.len(), 2);
        let d10 = map.get(&10).expect("day 10");
        assert_eq!(d10.day, "1");
        assert_eq!(d10.month_number, 7);
        assert_eq!(d10.month_name_en, "Rajab");
        assert_eq!(d10.year, "1448");
        assert_eq!(d10.designation, "AH");
    }

    #[test]
    fn caches_month_for_30_days_and_falls_back_when_stale() {
        let tmp = TempDir::new().expect("tempdir");
        let cache = FsCacheStore::new(tmp.path().to_path_buf());
        let clock = FixedClock(Cell::new(1_000));
        let d10 = NaiveDate::from_ymd_opt(2026, 12, 10).expect("date");
        let d20 = NaiveDate::from_ymd_opt(2026, 12, 20).expect("date");

        // 1. Cold fetch caches full month.
        let ok_http = StubHttp::ok(SAMPLE_CALENDAR_JSON);
        let ok_lookup = AladhanHijriLookup::new(&ok_http);
        let r1 = HijriResolver::new(&ok_lookup, &cache, &clock).resolve(
            d10,
            HijriSource::Aladhan,
            false,
            0,
            false,
            true,
        );
        assert_eq!(r1.date.day, "1");
        assert!(!r1.is_stale);
        assert_eq!(ok_http.calls.get(), 1);

        // 2. Different day in same month hits cache with zero HTTP calls.
        let offline_http = StubHttp::err("offline");
        let offline_lookup = AladhanHijriLookup::new(&offline_http);
        let r2 = HijriResolver::new(&offline_lookup, &cache, &clock).resolve(
            d20,
            HijriSource::Aladhan,
            false,
            0,
            false,
            true,
        );
        assert_eq!(r2.date.day, "11");
        assert!(!r2.is_stale);
        assert_eq!(offline_http.calls.get(), 0);

        // 3. After 30 days offline, serves stale entry.
        clock.0.set(1_000 + HIJRI_TTL_SECS + 1);
        let r3 = HijriResolver::new(&offline_lookup, &cache, &clock).resolve(
            d20,
            HijriSource::Aladhan,
            false,
            0,
            false,
            true,
        );
        assert_eq!(r3.date.day, "11");
        assert!(r3.is_stale);
    }

    #[test]
    fn offline_cold_miss_cli_shift_local_mode_and_oneline_skip_http() {
        let tmp = TempDir::new().expect("tempdir");
        let cache = FsCacheStore::new(tmp.path().to_path_buf());
        let clock = FixedClock(Cell::new(1_000));
        let d20 = NaiveDate::from_ymd_opt(2026, 12, 20).expect("date");
        let http = StubHttp::err("offline");
        let lookup = AladhanHijriLookup::new(&http);
        let resolver = HijriResolver::new(&lookup, &cache, &clock);

        // Cold offline miss uses local + offline_shift (-1 => 10 Rajab 1448).
        let r_offline = resolver.resolve(d20, HijriSource::Aladhan, false, -1, false, true);
        assert_eq!(r_offline.date.day, "10");
        assert!(!r_offline.is_stale);
        assert_eq!(http.calls.get(), 1);

        // CLI --hijri-shift override skips HTTP completely.
        let r_cli = resolver.resolve(d20, HijriSource::Aladhan, true, 1, false, true);
        assert_eq!(r_cli.date.day, "12");
        assert_eq!(http.calls.get(), 1);

        // Local source skips HTTP completely.
        let r_local = resolver.resolve(d20, HijriSource::Local, false, 0, false, true);
        assert_eq!(r_local.date.day, "11");
        assert_eq!(http.calls.get(), 1);

        // allow_network = false (--oneline) skips HTTP completely.
        let r_oneline = resolver.resolve(d20, HijriSource::Aladhan, false, 0, false, false);
        assert_eq!(r_oneline.date.day, "11");
        assert_eq!(http.calls.get(), 1);
    }
}
