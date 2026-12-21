pub(crate) mod dto;

use chrono::NaiveDate;

use crate::domain::location::Coordinates;
use crate::domain::options::{CalculationMethod, JuristicSchool};
use crate::domain::prayer::PrayerSchedule;
use crate::error::{PrayError, SecretString};
use crate::http::HttpClient;

/// Verified IslamicAPI v1 prayer-times endpoint.
pub const PRAYER_TIME_ENDPOINT: &str = "https://islamicapi.com/api/v1/prayer-time/";

/// Upstream prayer-times provider seam.
pub trait PrayerProvider {
    /// Fetches a single day's prayer schedule for the given coordinates and options.
    fn fetch_schedule(
        &self,
        coords: Coordinates,
        date: NaiveDate,
        method: CalculationMethod,
        school: JuristicSchool,
    ) -> Result<PrayerSchedule, PrayError>;
}

/// HTTP-backed client for `https://islamicapi.com/api/v1/prayer-time/`.
pub struct IslamicApiClient<'a, H: HttpClient> {
    http: &'a H,
    api_key: SecretString,
}

impl<'a, H: HttpClient> IslamicApiClient<'a, H> {
    /// Creates a new [`IslamicApiClient`] borrowing an [`HttpClient`].
    pub fn new(http: &'a H, api_key: SecretString) -> Self {
        Self { http, api_key }
    }
}

impl<H: HttpClient> PrayerProvider for IslamicApiClient<'_, H> {
    fn fetch_schedule(
        &self,
        coords: Coordinates,
        date: NaiveDate,
        method: CalculationMethod,
        school: JuristicSchool,
    ) -> Result<PrayerSchedule, PrayError> {
        let lat = format!("{:.6}", coords.lat());
        let lon = format!("{:.6}", coords.lon());
        let method_id = method.api_id().to_string();
        let school_id = school.api_id().to_string();
        let date_str = date.format("%Y-%m-%d").to_string();

        let body = self.http.get_json(
            PRAYER_TIME_ENDPOINT,
            &[
                ("lat", &lat),
                ("lon", &lon),
                ("method", &method_id),
                ("school", &school_id),
                ("date", &date_str),
                ("api_key", self.api_key.expose()),
            ],
        )?;

        let dto: dto::PrayerResponseDto = serde_json::from_str(&body)
            .map_err(|err| PrayError::Parse(format!("invalid prayer-time JSON: {err}")))?;

        dto::into_domain(dto, method, school)
    }
}
