use chrono_tz::Tz;
use serde::Deserialize;

use crate::cache::{tz_cache_key, CacheLookup, CacheStore, TZ_TTL_SECS};
use crate::clock::Clock;
use crate::domain::location::{Coordinates, Location};
use crate::error::PrayError;
use crate::http::HttpClient;

/// Keyless Open-Meteo endpoint returning IANA timezone metadata for coordinates.
pub const OPEN_METEO_TIMEZONE_URL: &str = "https://api.open-meteo.com/v1/forecast";

/// Lookup seam resolving geographic coordinates to an IANA timezone identifier.
pub trait TimezoneLookup {
    /// Returns the IANA timezone string (e.g., `"America/Chicago"`) for `coords`.
    fn lookup(&self, coords: Coordinates) -> Result<String, PrayError>;
}

/// [`TimezoneLookup`] adapter backed by Open-Meteo's keyless forecast endpoint.
pub struct OpenMeteoTimezoneLookup<'a, H: HttpClient> {
    http: &'a H,
}

impl<'a, H: HttpClient> OpenMeteoTimezoneLookup<'a, H> {
    /// Creates a new [`OpenMeteoTimezoneLookup`].
    pub fn new(http: &'a H) -> Self {
        Self { http }
    }
}

#[derive(Debug, Deserialize)]
struct OpenMeteoTimezoneResponse {
    timezone: Option<String>,
}

impl<H: HttpClient> TimezoneLookup for OpenMeteoTimezoneLookup<'_, H> {
    fn lookup(&self, coords: Coordinates) -> Result<String, PrayError> {
        let lat = format!("{:.4}", coords.lat());
        let lon = format!("{:.4}", coords.lon());
        let body = self.http.get_json(
            OPEN_METEO_TIMEZONE_URL,
            &[
                ("latitude", &lat),
                ("longitude", &lon),
                ("timezone", "auto"),
                ("forecast_days", "1"),
            ],
        )?;

        let parsed: OpenMeteoTimezoneResponse = serde_json::from_str(&body)
            .map_err(|err| PrayError::Parse(format!("invalid timezone JSON: {err}")))?;

        let tz_name = parsed
            .timezone
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| PrayError::Parse("Open-Meteo response missing timezone field".into()))?;

        tz_name.parse::<Tz>().map_err(|_| {
            PrayError::Parse(format!(
                "Open-Meteo returned unrecognized IANA timezone `{tz_name}`"
            ))
        })?;

        Ok(tz_name)
    }
}

/// Host operating system timezone detection seam.
pub trait SystemTimezone {
    /// Returns the host machine's local IANA timezone if it can be determined.
    fn local_timezone(&self) -> Option<Tz>;
}

/// Production [`SystemTimezone`] backed by `iana-time-zone`.
#[derive(Debug, Default, Clone, Copy)]
pub struct IanaSystemTimezone;

impl SystemTimezone for IanaSystemTimezone {
    fn local_timezone(&self) -> Option<Tz> {
        iana_time_zone::get_timezone()
            .ok()
            .and_then(|name| name.parse::<Tz>().ok())
    }
}

/// Result of resolving the schedule's IANA timezone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedTimezone {
    /// Resolved IANA timezone.
    pub tz: Tz,
    /// `true` when returned from stale cached timezone data while offline.
    pub is_stale: bool,
    /// Optional user-facing warning emitted when falling back to system timezone or UTC.
    pub warning: Option<String>,
}

/// Resolves an IANA timezone using explicit overrides, location metadata, cached/live
/// Open-Meteo lookups, host system timezone, and finally UTC.
pub struct TimezoneResolver<'a, T: TimezoneLookup, S: SystemTimezone, C: CacheStore, K: Clock> {
    lookup: &'a T,
    sys_tz: &'a S,
    cache: &'a C,
    clock: &'a K,
}

impl<'a, T: TimezoneLookup, S: SystemTimezone, C: CacheStore, K: Clock>
    TimezoneResolver<'a, T, S, C, K>
{
    /// Creates a new [`TimezoneResolver`].
    pub fn new(lookup: &'a T, sys_tz: &'a S, cache: &'a C, clock: &'a K) -> Self {
        Self {
            lookup,
            sys_tz,
            cache,
            clock,
        }
    }

    /// Resolves the timezone for `location` without failing when Open-Meteo is unreachable.
    pub fn resolve(
        &self,
        explicit_tz: Option<Tz>,
        location: &Location,
        no_cache: bool,
    ) -> ResolvedTimezone {
        if let Some(tz) = explicit_tz {
            return ResolvedTimezone {
                tz,
                is_stale: false,
                warning: None,
            };
        }

        if let Some(tz) = location
            .timezone
            .as_deref()
            .and_then(|s| s.parse::<Tz>().ok())
        {
            return ResolvedTimezone {
                tz,
                is_stale: false,
                warning: None,
            };
        }

        let key = tz_cache_key(location.coords);
        let now = self.clock.unix_secs();

        let stale = if no_cache {
            None
        } else {
            match self.cache.get::<String>(&key, now) {
                CacheLookup::Fresh(tz_str) => {
                    if let Ok(tz) = tz_str.parse::<Tz>() {
                        return ResolvedTimezone {
                            tz,
                            is_stale: false,
                            warning: None,
                        };
                    }
                    None
                }
                CacheLookup::Stale(tz_str) => tz_str.parse::<Tz>().ok(),
                CacheLookup::Miss => None,
            }
        };

        match self.lookup.lookup(location.coords) {
            Ok(tz_str) => {
                if let Ok(tz) = tz_str.parse::<Tz>() {
                    let _ = self.cache.put(&key, &tz_str, TZ_TTL_SECS, now);
                    return ResolvedTimezone {
                        tz,
                        is_stale: false,
                        warning: None,
                    };
                }
            }
            Err(_) => {
                if let Some(tz) = stale {
                    return ResolvedTimezone {
                        tz,
                        is_stale: true,
                        warning: None,
                    };
                }
            }
        }

        if let Some(sys_tz) = self.sys_tz.local_timezone() {
            ResolvedTimezone {
                tz: sys_tz,
                is_stale: false,
                warning: Some(format!(
                    "warning: could not resolve timezone via Open-Meteo; using system timezone {} (pass --tz to override)",
                    sys_tz.name()
                )),
            }
        } else {
            ResolvedTimezone {
                tz: chrono_tz::UTC,
                is_stale: false,
                warning: Some(
                    "warning: could not resolve timezone via Open-Meteo or system clock; using UTC (pass --tz to override)"
                        .to_string(),
                ),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cache::FsCacheStore;
    use crate::domain::location::LocationSource;
    use std::cell::Cell;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    use tempfile::TempDir;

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

        fn err(err: PrayError) -> Self {
            Self {
                response: Err(err),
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

    struct StubSysTz(Option<Tz>);
    impl SystemTimezone for StubSysTz {
        fn local_timezone(&self) -> Option<Tz> {
            self.0
        }
    }

    struct FixedClock(Cell<u64>);
    impl Clock for FixedClock {
        fn now(&self) -> SystemTime {
            UNIX_EPOCH + Duration::from_secs(self.0.get())
        }
    }

    fn coords_location(tz: Option<&str>) -> Location {
        let coords = Coordinates::new(33.9652, -86.0322).expect("coords");
        Location {
            coords,
            label: coords.label(),
            timezone: tz.map(str::to_string),
            source: LocationSource::ExplicitCoords,
        }
    }

    #[test]
    fn explicit_override_and_location_tz_skip_network() {
        let tmp = TempDir::new().expect("tempdir");
        let cache = FsCacheStore::new(tmp.path().to_path_buf());
        let http = StubHttp::err(PrayError::Network("should not be called".into()));
        let lookup = OpenMeteoTimezoneLookup::new(&http);
        let sys = StubSysTz(Some(chrono_tz::UTC));
        let clock = FixedClock(Cell::new(1_000));
        let resolver = TimezoneResolver::new(&lookup, &sys, &cache, &clock);

        let r1 = resolver.resolve(
            Some(chrono_tz::Europe::Paris),
            &coords_location(Some("America/Chicago")),
            false,
        );
        assert_eq!(r1.tz, chrono_tz::Europe::Paris);
        assert_eq!(http.calls.get(), 0);

        let r2 = resolver.resolve(None, &coords_location(Some("America/Chicago")), false);
        assert_eq!(r2.tz, chrono_tz::America::Chicago);
        assert_eq!(http.calls.get(), 0);
    }

    #[test]
    fn caches_open_meteo_lookup_and_falls_back_when_stale() {
        let tmp = TempDir::new().expect("tempdir");
        let cache = FsCacheStore::new(tmp.path().to_path_buf());
        let sys = StubSysTz(Some(chrono_tz::Europe::London));
        let clock = FixedClock(Cell::new(1_000));
        let loc = coords_location(None);

        let ok_http = StubHttp::ok(
            r#"{"latitude":33.96,"longitude":-86.03,"timezone":"America/Chicago","timezone_abbreviation":"GMT-6"}"#,
        );
        let ok_lookup = OpenMeteoTimezoneLookup::new(&ok_http);
        let r1 = TimezoneResolver::new(&ok_lookup, &sys, &cache, &clock).resolve(None, &loc, false);
        assert_eq!(r1.tz, chrono_tz::America::Chicago);
        assert!(!r1.is_stale);
        assert_eq!(ok_http.calls.get(), 1);

        // Warm hit uses cache with zero HTTP calls.
        let never_http = StubHttp::err(PrayError::Network("offline".into()));
        let never_lookup = OpenMeteoTimezoneLookup::new(&never_http);
        let r2 =
            TimezoneResolver::new(&never_lookup, &sys, &cache, &clock).resolve(None, &loc, false);
        assert_eq!(r2.tz, chrono_tz::America::Chicago);
        assert!(!r2.is_stale);
        assert_eq!(never_http.calls.get(), 0);

        // Expire cache (30d + 1s) + offline -> stale cache fallback.
        clock.0.set(1_000 + TZ_TTL_SECS + 1);
        let r3 =
            TimezoneResolver::new(&never_lookup, &sys, &cache, &clock).resolve(None, &loc, false);
        assert_eq!(r3.tz, chrono_tz::America::Chicago);
        assert!(r3.is_stale);
        assert!(r3.warning.is_none());
    }

    #[test]
    fn falls_back_to_system_tz_then_utc_when_cold_and_offline() {
        let tmp = TempDir::new().expect("tempdir");
        let cache = FsCacheStore::new(tmp.path().to_path_buf());
        let http = StubHttp::err(PrayError::Network("offline".into()));
        let lookup = OpenMeteoTimezoneLookup::new(&http);
        let clock = FixedClock(Cell::new(1_000));
        let loc = coords_location(None);

        let sys_some = StubSysTz(Some(chrono_tz::America::New_York));
        let r1 =
            TimezoneResolver::new(&lookup, &sys_some, &cache, &clock).resolve(None, &loc, false);
        assert_eq!(r1.tz, chrono_tz::America::New_York);
        assert!(r1
            .warning
            .as_deref()
            .unwrap_or("")
            .contains("America/New_York"));

        let sys_none = StubSysTz(None);
        let r2 =
            TimezoneResolver::new(&lookup, &sys_none, &cache, &clock).resolve(None, &loc, false);
        assert_eq!(r2.tz, chrono_tz::UTC);
        assert!(r2.warning.as_deref().unwrap_or("").contains("UTC"));
    }

    #[test]
    fn lookup_rejects_missing_or_invalid_timezone() {
        let missing_http = StubHttp::ok(r#"{"latitude":0.0,"longitude":0.0}"#);
        let missing = OpenMeteoTimezoneLookup::new(&missing_http);
        assert!(matches!(
            missing.lookup(Coordinates::new(0.0, 0.0).expect("coords")),
            Err(PrayError::Parse(_))
        ));

        let bad_http = StubHttp::ok(r#"{"timezone":"Not/A_Zone"}"#);
        let bad = OpenMeteoTimezoneLookup::new(&bad_http);
        assert!(matches!(
            bad.lookup(Coordinates::new(0.0, 0.0).expect("coords")),
            Err(PrayError::Parse(_))
        ));
    }
}
