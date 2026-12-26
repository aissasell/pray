use serde::Deserialize;

use crate::domain::location::{format_location_label, Coordinates, Location, LocationSource};
use crate::error::PrayError;
use crate::http::HttpClient;

/// Keyless Open-Meteo forward geocoding endpoint.
pub const OPEN_METEO_GEOCODING_URL: &str = "https://geocoding-api.open-meteo.com/v1/search";

/// Forward geocoder resolving `(city, country)` into coordinates.
pub trait Geocoder {
    /// Resolves a city and country pair into a [`Location`].
    fn geocode(&self, city: &str, country: &str) -> Result<Location, PrayError>;
}

/// [`Geocoder`] adapter backed by Open-Meteo Geocoding API.
pub struct OpenMeteoGeocoder<'a, H: HttpClient> {
    http: &'a H,
}

impl<'a, H: HttpClient> OpenMeteoGeocoder<'a, H> {
    /// Creates a new [`OpenMeteoGeocoder`].
    pub fn new(http: &'a H) -> Self {
        Self { http }
    }
}

#[derive(Debug, Deserialize)]
struct OpenMeteoResponse {
    results: Option<Vec<OpenMeteoResult>>,
}

#[derive(Debug, Deserialize)]
struct OpenMeteoResult {
    name: String,
    latitude: f64,
    longitude: f64,
    country_code: Option<String>,
    country: Option<String>,
    admin1: Option<String>,
    timezone: Option<String>,
    population: Option<u64>,
}

impl<H: HttpClient> Geocoder for OpenMeteoGeocoder<'_, H> {
    fn geocode(&self, city: &str, country: &str) -> Result<Location, PrayError> {
        let city_trimmed = city.trim();
        let country_trimmed = country.trim();

        let body = self.http.get_json(
            OPEN_METEO_GEOCODING_URL,
            &[
                ("name", city_trimmed),
                ("count", "10"),
                ("language", "en"),
                ("format", "json"),
            ],
        )?;

        let response: OpenMeteoResponse = serde_json::from_str(&body)
            .map_err(|err| PrayError::Parse(format!("invalid geocoding JSON: {err}")))?;

        let results = response.results.unwrap_or_default();
        let best = results
            .into_iter()
            .filter(|r| country_matches(country_trimmed, r.country.as_deref(), r.country_code.as_deref()))
            .max_by_key(|r| r.population.unwrap_or(0))
            .ok_or_else(|| {
                PrayError::Location(format!(
                    "no geocoding match found for `{city_trimmed}, {country_trimmed}`; check spelling or pass --lat and --lon directly"
                ))
            })?;

        let coords = Coordinates::new(best.latitude, best.longitude)
            .map_err(|err| PrayError::Location(err.to_string()))?;

        let label = format_location_label(
            Some(&best.name),
            best.admin1.as_deref(),
            best.country.as_deref(),
            best.country_code.as_deref(),
            true,
            &coords.label(),
        );

        Ok(Location {
            coords,
            label,
            timezone: best.timezone,
            source: LocationSource::Geocoded,
        })
    }
}

fn country_matches(requested: &str, name: Option<&str>, code: Option<&str>) -> bool {
    let req = requested.to_ascii_lowercase();
    let normalized_req = match req.as_str() {
        "uk" => "gb",
        "usa" | "u.s." | "u.s.a." => "us",
        other => other,
    };

    if let Some(cc) = code {
        if cc.eq_ignore_ascii_case(normalized_req) {
            return true;
        }
    }
    if let Some(cname) = name {
        let lower = cname.to_ascii_lowercase();
        if lower == req || lower == normalized_req {
            return true;
        }
        if req == "uk" && lower == "united kingdom" {
            return true;
        }
        if normalized_req == "us" && lower == "united states" {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    struct StubHttp(String);
    impl HttpClient for StubHttp {
        fn get_json(&self, _url: &str, _query: &[(&str, &str)]) -> Result<String, PrayError> {
            Ok(self.0.clone())
        }
    }

    #[test]
    fn picks_highest_population_matching_country_alias() {
        let json = r#"{
            "results": [
                {"name":"London","latitude":42.98,"longitude":-81.25,"country_code":"CA","country":"Canada","admin1":"Ontario","population":422324},
                {"name":"London","latitude":51.5074,"longitude":-0.1278,"country_code":"GB","country":"United Kingdom","admin1":"England","timezone":"Europe/London","population":8961989}
            ]
        }"#;
        let http = StubHttp(json.to_string());
        let geocoder = OpenMeteoGeocoder::new(&http);
        let loc = geocoder.geocode("London", "UK").expect("should match GB");
        assert_eq!(loc.label, "London, England, United Kingdom");
        assert_eq!(loc.timezone.as_deref(), Some("Europe/London"));
        assert!((loc.coords.lat() - 51.5074).abs() < 1e-4);
    }

    #[test]
    fn omits_united_states_and_displays_state() {
        let json = r#"{
            "results": [
                {"name":"Austin","latitude":30.2672,"longitude":-97.7431,"country_code":"US","country":"United States","admin1":"Texas","timezone":"America/Chicago","population":979882}
            ]
        }"#;
        let http = StubHttp(json.to_string());
        let geocoder = OpenMeteoGeocoder::new(&http);
        let loc = geocoder.geocode("Austin", "USA").expect("should match US");
        assert_eq!(loc.label, "Austin, Texas");
        assert_eq!(loc.timezone.as_deref(), Some("America/Chicago"));
    }

    #[test]
    fn returns_location_error_when_no_match() {
        let http = StubHttp(r#"{"results":[]}"#.to_string());
        let geocoder = OpenMeteoGeocoder::new(&http);
        let err = geocoder
            .geocode("Atlantis", "ZZ")
            .expect_err("expected error");
        assert!(matches!(err, PrayError::Location(_)));
    }
}
