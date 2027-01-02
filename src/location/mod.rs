pub mod geocoder;
pub mod ip;
pub mod timezone;

use crate::cache::{
    geo_cache_key, CacheLookup, CacheStore, GEO_TTL_SECS, IP_CACHE_KEY, IP_TTL_SECS,
};
use crate::clock::Clock;
use crate::domain::location::{Coordinates, Location, LocationSource};
use crate::error::PrayError;
use crate::location::geocoder::Geocoder;
use crate::location::ip::IpLocator;

/// Location input derived from CLI flags or saved config.
#[derive(Debug, Clone)]
pub enum LocationRequest {
    /// Explicit `--lat` and `--lon` CLI flags.
    CliCoords(Coordinates),
    /// Explicit `--city` and `--country` CLI flags.
    CliCity {
        /// City name.
        city: String,
        /// Country name or ISO code.
        country: String,
    },
    /// Forced IP auto-detection (`--auto`).
    ForceAuto,
    /// Saved coordinate pair from `config.toml`.
    ConfigCoords {
        /// Validated coordinates.
        coords: Coordinates,
        /// Optional display label.
        label: Option<String>,
    },
    /// Saved city/country from `config.toml`.
    ConfigCity {
        /// City name.
        city: String,
        /// Country name or ISO code.
        country: String,
    },
    /// No location configured; fall back to IP auto-detection.
    DefaultAuto,
}

/// Result of resolving a location, including whether stale cache data was used.
#[derive(Debug, Clone)]
pub struct ResolvedLocation {
    /// Resolved location.
    pub location: Location,
    /// `true` if returned via offline stale-cache fallback.
    pub is_stale: bool,
}

/// Orchestrates the 5-step location precedence pipeline with caching and stale fallback.
pub struct LocationResolver<'a, G: Geocoder, I: IpLocator, C: CacheStore, K: Clock> {
    geocoder: &'a G,
    ip_locator: &'a I,
    cache: &'a C,
    clock: &'a K,
}

impl<'a, G: Geocoder, I: IpLocator, C: CacheStore, K: Clock> LocationResolver<'a, G, I, C, K> {
    /// Creates a new [`LocationResolver`].
    pub fn new(geocoder: &'a G, ip_locator: &'a I, cache: &'a C, clock: &'a K) -> Self {
        Self {
            geocoder,
            ip_locator,
            cache,
            clock,
        }
    }

    /// Resolves `request` into a [`ResolvedLocation`].
    pub fn resolve(
        &self,
        request: &LocationRequest,
        no_cache: bool,
    ) -> Result<ResolvedLocation, PrayError> {
        match request {
            LocationRequest::CliCoords(coords) => Ok(ResolvedLocation {
                location: Location {
                    coords: *coords,
                    label: coords.label(),
                    timezone: None,
                    source: LocationSource::ExplicitCoords,
                },
                is_stale: false,
            }),
            LocationRequest::ConfigCoords { coords, label } => Ok(ResolvedLocation {
                location: Location {
                    coords: *coords,
                    label: label.clone().unwrap_or_else(|| coords.label()),
                    timezone: None,
                    source: LocationSource::ConfigCoords,
                },
                is_stale: false,
            }),
            LocationRequest::CliCity { city, country }
            | LocationRequest::ConfigCity { city, country } => {
                self.resolve_city(city, country, no_cache)
            }
            LocationRequest::ForceAuto | LocationRequest::DefaultAuto => self.resolve_ip(no_cache),
        }
    }

    fn resolve_city(
        &self,
        city: &str,
        country: &str,
        no_cache: bool,
    ) -> Result<ResolvedLocation, PrayError> {
        let key = geo_cache_key(country, city);
        let now = self.clock.unix_secs();

        let stale = if no_cache {
            None
        } else {
            match self.cache.get::<Location>(&key, now) {
                CacheLookup::Fresh(location) => {
                    return Ok(ResolvedLocation {
                        location,
                        is_stale: false,
                    });
                }
                CacheLookup::Stale(location) => Some(location),
                CacheLookup::Miss => None,
            }
        };

        match self.geocoder.geocode(city, country) {
            Ok(location) => {
                let _ = self.cache.put(&key, &location, GEO_TTL_SECS, now);
                Ok(ResolvedLocation {
                    location,
                    is_stale: false,
                })
            }
            Err(err) => {
                if let Some(cached) = stale.filter(|_| can_fallback_location(&err)) {
                    Ok(ResolvedLocation {
                        location: cached,
                        is_stale: true,
                    })
                } else {
                    Err(err)
                }
            }
        }
    }

    fn resolve_ip(&self, no_cache: bool) -> Result<ResolvedLocation, PrayError> {
        let now = self.clock.unix_secs();

        let stale = if no_cache {
            None
        } else {
            match self.cache.get::<Location>(IP_CACHE_KEY, now) {
                CacheLookup::Fresh(location) => {
                    return Ok(ResolvedLocation {
                        location,
                        is_stale: false,
                    });
                }
                CacheLookup::Stale(location) => Some(location),
                CacheLookup::Miss => None,
            }
        };

        match self.ip_locator.detect() {
            Ok(location) => {
                let _ = self.cache.put(IP_CACHE_KEY, &location, IP_TTL_SECS, now);
                Ok(ResolvedLocation {
                    location,
                    is_stale: false,
                })
            }
            Err(err) => {
                if let Some(cached) = stale.filter(|_| can_fallback_location(&err)) {
                    Ok(ResolvedLocation {
                        location: cached,
                        is_stale: true,
                    })
                } else {
                    Err(err)
                }
            }
        }
    }
}

/// IP and geocoding adapters wrap transient transport errors in `PrayError::Location`.
fn can_fallback_location(err: &PrayError) -> bool {
    err.allows_stale_fallback() || matches!(err, PrayError::Location(_))
}
