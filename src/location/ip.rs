use serde::Deserialize;

use crate::domain::location::{format_location_label, Coordinates, Location, LocationSource};
use crate::error::PrayError;
use crate::http::HttpClient;

/// Keyless HTTPS IP geolocation endpoint.
pub const IPWHOIS_URL: &str = "https://ipwho.is/";

/// Keyless IP geolocation lookup seam.
pub trait IpLocator {
    /// Detects the caller's approximate location from its public IP address.
    fn detect(&self) -> Result<Location, PrayError>;
}

/// [`IpLocator`] adapter backed by `https://ipwho.is/`.
pub struct IpWhoIsLocator<'a, H: HttpClient> {
    http: &'a H,
}

impl<'a, H: HttpClient> IpWhoIsLocator<'a, H> {
    /// Creates a new [`IpWhoIsLocator`].
    pub fn new(http: &'a H) -> Self {
        Self { http }
    }
}

#[derive(Debug, Deserialize)]
struct IpWhoIsResponse {
    success: bool,
    message: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    city: Option<String>,
    region: Option<String>,
    country: Option<String>,
    country_code: Option<String>,
    timezone: Option<IpWhoIsTimezone>,
}

#[derive(Debug, Deserialize)]
struct IpWhoIsTimezone {
    id: Option<String>,
}

impl<H: HttpClient> IpLocator for IpWhoIsLocator<'_, H> {
    fn detect(&self) -> Result<Location, PrayError> {
        let body = self.http.get_json(IPWHOIS_URL, &[]).map_err(|err| {
            PrayError::Location(format!(
                "IP auto-detection failed ({err}); pass --city/--country or --lat/--lon instead"
            ))
        })?;

        let response: IpWhoIsResponse = serde_json::from_str(&body)
            .map_err(|err| PrayError::Parse(format!("invalid IP geolocation JSON: {err}")))?;

        if !response.success {
            let reason = response
                .message
                .unwrap_or_else(|| "provider returned failure".to_string());
            return Err(PrayError::Location(format!(
                "IP auto-detection failed ({reason}); pass --city/--country or --lat/--lon instead"
            )));
        }

        let lat = response
            .latitude
            .ok_or_else(|| PrayError::Location("IP response missing latitude".into()))?;
        let lon = response
            .longitude
            .ok_or_else(|| PrayError::Location("IP response missing longitude".into()))?;
        let coords =
            Coordinates::new(lat, lon).map_err(|err| PrayError::Location(err.to_string()))?;

        let label = format_location_label(
            response.city.as_deref(),
            response.region.as_deref(),
            response.country.as_deref(),
            response.country_code.as_deref(),
            false,
            &coords.label(),
        );

        Ok(Location {
            coords,
            label,
            timezone: response.timezone.and_then(|tz| tz.id),
            source: LocationSource::IpAuto,
        })
    }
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
    fn parses_valid_ip_response() {
        let json = r#"{
            "success": true,
            "latitude": 33.9652,
            "longitude": -86.0322,
            "city": "Gadsden",
            "region": "Alabama",
            "country": "United States",
            "country_code": "US",
            "timezone": { "id": "America/Chicago" }
        }"#;
        let http = StubHttp(json.to_string());
        let locator = IpWhoIsLocator::new(&http);
        let loc = locator.detect().expect("valid ip location");
        assert_eq!(loc.label, "Gadsden, Alabama");
        assert_eq!(loc.timezone.as_deref(), Some("America/Chicago"));
        assert_eq!(loc.source, LocationSource::IpAuto);
    }

    #[test]
    fn parses_non_us_and_us_without_region() {
        let uk_json = r#"{
            "success": true,
            "latitude": 51.5074,
            "longitude": -0.1278,
            "city": "London",
            "region": "England",
            "country": "United Kingdom",
            "country_code": "GB",
            "timezone": { "id": "Europe/London" }
        }"#;
        let http = StubHttp(uk_json.to_string());
        let locator = IpWhoIsLocator::new(&http);
        let loc = locator.detect().expect("valid uk location");
        assert_eq!(loc.label, "London, United Kingdom");

        let us_no_region = r#"{
            "success": true,
            "latitude": 33.9652,
            "longitude": -86.0322,
            "city": "Gadsden",
            "country": "United States",
            "country_code": "US",
            "timezone": { "id": "America/Chicago" }
        }"#;
        let http2 = StubHttp(us_no_region.to_string());
        let locator2 = IpWhoIsLocator::new(&http2);
        let loc2 = locator2.detect().expect("valid us location");
        assert_eq!(loc2.label, "Gadsden");
    }

    #[test]
    fn handles_provider_failure() {
        let json = r#"{"success": false, "message": "reserved range"}"#;
        let http = StubHttp(json.to_string());
        let locator = IpWhoIsLocator::new(&http);
        let err = locator.detect().expect_err("expected error");
        assert!(matches!(err, PrayError::Location(_)));
    }
}
