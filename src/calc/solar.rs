use chrono::{DateTime, Datelike, Duration, NaiveDate, Offset, TimeZone, Utc};
use chrono_tz::Tz;

/// Solar equatorial position and equation of time at a given UTC instant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolarPosition {
    /// Apparent solar declination in degrees.
    pub declination_deg: f64,
    /// Equation of time in hours (`apparent - mean`).
    pub eqt_hours: f64,
}

/// Converts a UTC timestamp to a fractional Julian Day.
pub fn julian_day_from_utc(dt: DateTime<Utc>) -> f64 {
    dt.timestamp_millis() as f64 / 86_400_000.0 + 2_440_587.5
}

/// Computes low-precision apparent solar declination and equation of time
/// using the standard USNO/Meeus approximation (accurate to ~0.01° / ~1s).
pub fn solar_position(dt: DateTime<Utc>) -> SolarPosition {
    let d = julian_day_from_utc(dt) - 2_451_545.0;

    let g = (357.529 + 0.98560028 * d).rem_euclid(360.0);
    let q = (280.459 + 0.98564736 * d).rem_euclid(360.0);
    let g_rad = g.to_radians();
    let l = (q + 1.915 * g_rad.sin() + 0.020 * (2.0 * g_rad).sin()).rem_euclid(360.0);
    let l_rad = l.to_radians();

    let e = (23.439 - 0.00000036 * d).to_radians();

    let ra_deg = (e.cos() * l_rad.sin())
        .atan2(l_rad.cos())
        .to_degrees()
        .rem_euclid(360.0);
    let ra_hours = ra_deg / 15.0;

    let declination_deg = (e.sin() * l_rad.sin()).asin().to_degrees();
    let eqt_hours = (q / 15.0 - ra_hours + 12.0).rem_euclid(24.0) - 12.0;

    SolarPosition {
        declination_deg,
        eqt_hours,
    }
}

/// Returns the local noon instant in `tz` for `date` along with its UTC offset in hours.
pub fn local_noon(date: NaiveDate, tz: Tz) -> (DateTime<Tz>, f64) {
    let noon = tz
        .with_ymd_and_hms(date.year(), date.month(), date.day(), 12, 0, 0)
        .earliest()
        .or_else(|| {
            date.and_hms_opt(12, 0, 0)
                .map(|naive| naive.and_utc().with_timezone(&tz))
        })
        .unwrap_or_else(|| Utc::now().with_timezone(&tz));
    let offset_hours = noon.offset().fix().local_minus_utc() as f64 / 3600.0;
    (noon, offset_hours)
}

/// Computes UTC solar transit (true solar noon) corresponding to the local civil date in `tz`.
///
/// Wraps `tz_offset_noon - lon / 15.0` into `[-12, 12)` so International Date Line timezones
/// (e.g., `Pacific/Kiritimati` at UTC+14, lon `-157.4°`) resolve to local midday rather than
/// shifting by a full day.
pub fn solar_transit_utc(date: NaiveDate, lon_deg: f64, tz: Tz) -> DateTime<Utc> {
    let (noon_local, tz_offset_noon) = local_noon(date, tz);
    let noon_utc = noon_local.with_timezone(&Utc);
    let mean_delta_hours = (tz_offset_noon - lon_deg / 15.0 + 12.0).rem_euclid(24.0) - 12.0;

    let initial_pos = solar_position(noon_utc);
    let t0 = add_hours(noon_utc, mean_delta_hours - initial_pos.eqt_hours);

    let refined_pos = solar_position(t0);
    add_hours(noon_utc, mean_delta_hours - refined_pos.eqt_hours)
}

/// Computes the solar hour angle in hours for a target altitude `altitude_deg`.
///
/// Returns `None` when the sun never reaches `altitude_deg` (polar day/night or
/// persistent summer twilight).
pub fn hour_angle_hours(lat_deg: f64, decl_deg: f64, altitude_deg: f64) -> Option<f64> {
    let lat_rad = lat_deg.to_radians();
    let decl_rad = decl_deg.to_radians();
    let alt_rad = altitude_deg.to_radians();

    let cos_h = (alt_rad.sin() - lat_rad.sin() * decl_rad.sin()) / (lat_rad.cos() * decl_rad.cos());
    if !cos_h.is_finite() || !(-1.0..=1.0).contains(&cos_h) {
        return None;
    }
    Some(cos_h.acos().to_degrees() / 15.0)
}

/// Computes the Asr solar altitude in degrees for the given shadow factor (`1.0` Shafi, `2.0` Hanafi).
pub fn asr_altitude_deg(lat_deg: f64, decl_deg: f64, shadow_factor: f64) -> f64 {
    let diff_rad = (lat_deg - decl_deg).abs().to_radians();
    (1.0 / (shadow_factor + diff_rad.tan())).atan().to_degrees()
}

/// Adds a fractional number of hours to a UTC timestamp, rounded to the nearest millisecond.
pub fn add_hours(dt: DateTime<Utc>, hours: f64) -> DateTime<Utc> {
    let millis = (hours * 3_600_000.0).round() as i64;
    dt + Duration::milliseconds(millis)
}
