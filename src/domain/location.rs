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

/// Returns `true` when the country represents the United States.
pub fn is_united_states(country: Option<&str>, country_code: Option<&str>) -> bool {
    if let Some(code) = country_code.map(str::trim) {
        if code.eq_ignore_ascii_case("US") {
            return true;
        }
    }
    if let Some(name) = country.map(str::trim) {
        let lower = name.to_ascii_lowercase();
        return matches!(
            lower.as_str(),
            "united states" | "united states of america" | "usa" | "us"
        );
    }
    false
}

/// Formats a human-readable location label.
///
/// For locations in the United States, `country` is omitted and `region` (the state)
/// is displayed instead (e.g., `"Gadsden, Alabama"`). For other countries, `region` is
/// included only when `include_non_us_region` is `true` and differs from `city`.
///
/// # Examples
///
/// ```
/// use pray::domain::location::format_location_label;
///
/// assert_eq!(
///     format_location_label(Some("Gadsden"), Some("Alabama"), Some("United States"), Some("US"), false, "33.9652, -86.0322"),
///     "Gadsden, Alabama"
/// );
/// assert_eq!(
///     format_location_label(Some("London"), Some("England"), Some("United Kingdom"), Some("GB"), true, "51.5074, -0.1278"),
///     "London, England, United Kingdom"
/// );
/// ```
pub fn format_location_label(
    city: Option<&str>,
    region: Option<&str>,
    country: Option<&str>,
    country_code: Option<&str>,
    include_non_us_region: bool,
    fallback: &str,
) -> String {
    let city = city.map(str::trim).filter(|s| !s.is_empty());
    let region = region.map(str::trim).filter(|s| !s.is_empty());
    let country = country.map(str::trim).filter(|s| !s.is_empty());

    if is_united_states(country, country_code) {
        return match (city, region) {
            (Some(c), Some(state)) => format!("{c}, {state}"),
            (Some(c), None) => c.to_string(),
            (None, Some(state)) => state.to_string(),
            (None, None) => fallback.to_string(),
        };
    }

    let mut parts = Vec::with_capacity(3);
    if let Some(c) = city {
        parts.push(c);
    }
    if include_non_us_region {
        if let Some(r) = region.filter(|r| city.is_none_or(|c| !r.eq_ignore_ascii_case(c))) {
            parts.push(r);
        }
    }
    if let Some(co) = country {
        parts.push(co);
    }

    if parts.is_empty() {
        fallback.to_string()
    } else {
        parts.join(", ")
    }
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

    #[test]
    fn format_location_label_shows_state_instead_of_united_states() {
        assert_eq!(
            format_location_label(
                Some("Gadsden"),
                Some("Alabama"),
                Some("United States"),
                Some("US"),
                false,
                "0.0000, 0.0000"
            ),
            "Gadsden, Alabama"
        );
        assert_eq!(
            format_location_label(
                Some("Gadsden"),
                None,
                Some("United States"),
                Some("US"),
                false,
                "0.0000, 0.0000"
            ),
            "Gadsden"
        );
        assert_eq!(
            format_location_label(
                None,
                Some("Texas"),
                Some("United States of America"),
                None,
                true,
                "0.0000, 0.0000"
            ),
            "Texas"
        );
        assert_eq!(
            format_location_label(None, None, Some("USA"), None, false, "33.9652, -86.0322"),
            "33.9652, -86.0322"
        );
    }

    #[test]
    fn format_location_label_keeps_non_us_country() {
        assert_eq!(
            format_location_label(
                Some("London"),
                Some("England"),
                Some("United Kingdom"),
                Some("GB"),
                false,
                "0.0000, 0.0000"
            ),
            "London, United Kingdom"
        );
        assert_eq!(
            format_location_label(
                Some("London"),
                Some("England"),
                Some("United Kingdom"),
                Some("GB"),
                true,
                "0.0000, 0.0000"
            ),
            "London, England, United Kingdom"
        );
    }
}
