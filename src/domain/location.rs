use serde::{Deserialize, Serialize};

use crate::error::PrayError;

/// Validated geographic coordinates in decimal degrees.
///
/// # Examples
///
/// ```
/// use pray::domain::location::Coordinates;
///
/// let makkah = Coordinates::new(21.4225, 39.8262).expect("valid coordinates");
/// assert_eq!(makkah.label(), "21.4225, 39.8262");
/// assert!(Coordinates::new(91.0, 0.0).is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Coordinates {
    lat: f64,
    lon: f64,
}

impl Coordinates {
    /// Constructs validated coordinates (`lat` in `-90.0..=90.0`, `lon` in `-180.0..=180.0`).
    pub fn new(lat: f64, lon: f64) -> Result<Self, PrayError> {
        if !lat.is_finite() || !(-90.0..=90.0).contains(&lat) {
            return Err(PrayError::Validation(format!(
                "latitude {lat} is out of range (expected -90.0..=90.0)"
            )));
        }
        if !lon.is_finite() || !(-180.0..=180.0).contains(&lon) {
            return Err(PrayError::Validation(format!(
                "longitude {lon} is out of range (expected -180.0..=180.0)"
            )));
        }
        Ok(Self { lat, lon })
    }

    /// Latitude in decimal degrees.
    pub fn lat(&self) -> f64 {
        self.lat
    }

    /// Longitude in decimal degrees.
    pub fn lon(&self) -> f64 {
        self.lon
    }

    /// Formatted fallback display label (e.g., `"21.4225, 39.8262"`).
    pub fn label(&self) -> String {
        format!("{:.4}, {:.4}", self.lat, self.lon)
    }
}

/// Origin of a resolved [`Location`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LocationSource {
    /// Supplied via `--lat` and `--lon` CLI flags.
    ExplicitCoords,
    /// Resolved by geocoding a city and country.
    Geocoded,
    /// Loaded from `[location]` coordinates in `config.toml`.
    ConfigCoords,
    /// Detected automatically via IP geolocation.
    IpAuto,
}

/// Resolved location ready for querying prayer schedules.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Location {
    /// Validated geographic coordinates.
    pub coords: Coordinates,
    /// Human-readable display label.
    pub label: String,
    /// Optional IANA timezone identifier provided by the resolver.
    pub timezone: Option<String>,
    /// Source used to obtain this location.
    pub source: LocationSource,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coordinates_reject_invalid_values() {
        assert!(Coordinates::new(-90.0, -180.0).is_ok());
        assert!(Coordinates::new(90.0, 180.0).is_ok());
        assert!(Coordinates::new(-90.1, 0.0).is_err());
        assert!(Coordinates::new(0.0, 180.1).is_err());
        assert!(Coordinates::new(f64::NAN, 0.0).is_err());
        assert!(Coordinates::new(0.0, f64::INFINITY).is_err());
    }
}
