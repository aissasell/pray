use chrono::NaiveDate;
use chrono_tz::Tz;
use clap::{Args, Parser, Subcommand};

use crate::domain::location::Coordinates;
use crate::domain::options::{
    validate_hijri_shift, CalculationMethod, ColorMode, HighLatitudeRule, HijriSource, IconMode,
    JuristicSchool,
};
use crate::error::PrayError;

/// Fast, offline-first Rust CLI for Islamic prayer times.
#[derive(Debug, Parser)]
#[command(
    name = "pray",
    version,
    about = "Calculate and display daily Islamic prayer times offline"
)]
pub struct Cli {
    /// Root prayer-time options.
    #[command(flatten)]
    pub prayer: PrayerArgs,

    /// Optional management subcommand.
    #[command(subcommand)]
    pub command: Option<Commands>,
}

/// Options for the default daily prayer times command.
#[derive(Debug, Clone, Args)]
pub struct PrayerArgs {
    /// City name to geocode (requires --country).
    #[arg(
        short = 'c',
        long,
        requires = "country",
        conflicts_with_all = ["lat", "lon", "auto"]
    )]
    pub city: Option<String>,

    /// Country name or ISO code to geocode (requires --city).
    #[arg(
        short = 'C',
        long,
        requires = "city",
        conflicts_with_all = ["lat", "lon", "auto"]
    )]
    pub country: Option<String>,

    /// Latitude in decimal degrees (-90.0..=90.0; requires --lon).
    #[arg(
        long,
        allow_hyphen_values = true,
        requires = "lon",
        conflicts_with_all = ["city", "country", "auto"]
    )]
    pub lat: Option<f64>,

    /// Longitude in decimal degrees (-180.0..=180.0; requires --lat).
    #[arg(
        long,
        allow_hyphen_values = true,
        requires = "lat",
        conflicts_with_all = ["city", "country", "auto"]
    )]
    pub lon: Option<f64>,

    /// IANA timezone override (e.g., America/Chicago).
    #[arg(long)]
    pub tz: Option<String>,

    /// Force automatic IP geolocation, overriding any saved default location.
    #[arg(
        long,
        conflicts_with_all = ["lat", "lon", "city", "country"]
    )]
    pub auto: bool,

    /// Show prayer times for a specific Gregorian date (YYYY-MM-DD).
    #[arg(short = 'd', long, conflicts_with = "tomorrow")]
    pub date: Option<String>,

    /// Show prayer times for tomorrow (in the resolved location's timezone).
    #[arg(short = 't', long, conflicts_with = "date")]
    pub tomorrow: bool,

    /// Astronomical calculation method (slug or numeric ID: 0-5, 7-23).
    #[arg(short = 'm', long)]
    pub method: Option<String>,

    /// Juristic school for Asr: shafi (standard) or hanafi.
    #[arg(short = 's', long)]
    pub school: Option<String>,

    /// High-latitude twilight adjustment rule.
    #[arg(long, value_enum)]
    pub high_lat: Option<HighLatitudeRule>,

    /// Hijri calendar source (aladhan monthly calendar or local tabular calculation).
    #[arg(long, value_enum)]
    pub hijri_source: Option<HijriSource>,

    /// Use local tabular Hijri date shifted by -2..=+2 days (overrides AlAdhan for this run).
    #[arg(long, allow_hyphen_values = true)]
    pub hijri_shift: Option<i8>,

    /// Include auxiliary times and prohibited prayer times.
    #[arg(short = 'a', long)]
    pub all: bool,

    /// Print a single compact line for shell prompts and status bars.
    #[arg(long, conflicts_with_all = ["all", "tomorrow", "date"])]
    pub oneline: bool,

    /// Format times using 12-hour clock with AM/PM.
    #[arg(long = "12h", conflicts_with = "h24")]
    pub h12: bool,

    /// Format times using 24-hour clock.
    #[arg(long = "24h", conflicts_with = "h12")]
    pub h24: bool,

    /// Icon set to use in terminal output.
    #[arg(long, value_enum)]
    pub icons: Option<IconMode>,

    /// When to emit ANSI color escape codes.
    #[arg(long, value_enum)]
    pub color: Option<ColorMode>,

    /// Bypass cache reads and stale fallback, refreshing cached entries on success.
    #[arg(long)]
    pub no_cache: bool,
}

/// Top-level management subcommands.
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Interactive first-run setup wizard (writes config.toml).
    Init,
    /// Inspect or update configuration.
    Config {
        /// Config subcommand action.
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// Inspect or manage the local disk cache.
    Cache {
        /// Cache subcommand action.
        #[command(subcommand)]
        action: CacheAction,
    },
}

/// Actions under `pray config`.
#[derive(Debug, Subcommand)]
pub enum ConfigAction {
    /// Print effective merged configuration.
    Show,
    /// Print the resolved path to config.toml.
    Path,
    /// Set a configuration key in config.toml.
    Set {
        /// Dot-notation key (e.g., defaults.school, location.timezone, tune.fajr).
        key: String,
        /// Value to store.
        #[arg(allow_hyphen_values = true)]
        value: String,
    },
    /// Remove a configuration key from config.toml.
    Unset {
        /// Dot-notation key to remove.
        key: String,
    },
}

/// Actions under `pray cache`.
#[derive(Debug, Subcommand)]
pub enum CacheAction {
    /// Show cache directory, entry count, and total size.
    Status,
    /// Delete all cached files.
    Clear,
}

impl PrayerArgs {
    /// Validates parsed values that require range or format checks beyond clap syntax.
    pub fn validate_date(&self) -> Result<Option<NaiveDate>, PrayError> {
        let Some(raw) = self.date.as_deref() else {
            return Ok(None);
        };
        let parsed = NaiveDate::parse_from_str(raw.trim(), "%Y-%m-%d").map_err(|_| {
            PrayError::Validation(format!(
                "invalid date `{raw}`; expected YYYY-MM-DD (e.g., 2026-12-20)"
            ))
        })?;
        // Ensure strict YYYY-MM-DD formatting (reject e.g. 2026-1-5).
        if parsed.format("%Y-%m-%d").to_string() != raw.trim() {
            return Err(PrayError::Validation(format!(
                "invalid date `{raw}`; expected zero-padded YYYY-MM-DD"
            )));
        }
        Ok(Some(parsed))
    }

    /// Validates paired `--lat`/`--lon` flags into [`Coordinates`].
    pub fn validate_coords(&self) -> Result<Option<Coordinates>, PrayError> {
        match (self.lat, self.lon) {
            (Some(lat), Some(lon)) => Ok(Some(Coordinates::new(lat, lon)?)),
            (None, None) => Ok(None),
            _ => Err(PrayError::Validation(
                "--lat and --lon must be supplied together".to_string(),
            )),
        }
    }

    /// Validates paired `--city`/`--country` flags as non-empty trimmed strings.
    pub fn validate_city_country(&self) -> Result<Option<(String, String)>, PrayError> {
        match (self.city.as_deref(), self.country.as_deref()) {
            (Some(city), Some(country)) => {
                let c = city.trim();
                let co = country.trim();
                if c.is_empty() || co.is_empty() {
                    return Err(PrayError::Validation(
                        "--city and --country must be non-empty".to_string(),
                    ));
                }
                Ok(Some((c.to_string(), co.to_string())))
            }
            (None, None) => Ok(None),
            _ => Err(PrayError::Validation(
                "--city and --country must be supplied together".to_string(),
            )),
        }
    }

    /// Validates the optional `--tz` IANA timezone flag.
    pub fn validate_tz(&self) -> Result<Option<Tz>, PrayError> {
        let Some(raw) = self.tz.as_deref() else {
            return Ok(None);
        };
        let trimmed = raw.trim();
        let tz = trimmed.parse::<Tz>().map_err(|_| {
            PrayError::Validation(format!(
                "invalid timezone `{trimmed}`; expected an IANA identifier (e.g., America/Chicago, Europe/London)"
            ))
        })?;
        Ok(Some(tz))
    }

    /// Validates the optional `--hijri-shift` flag (`-2..=+2`).
    pub fn validate_hijri_shift(&self) -> Result<Option<i8>, PrayError> {
        self.hijri_shift.map(validate_hijri_shift).transpose()
    }

    /// Parses the optional `--method` flag.
    pub fn parse_method(&self) -> Result<Option<CalculationMethod>, PrayError> {
        self.method.as_deref().map(str::parse).transpose()
    }

    /// Parses the optional `--school` flag.
    pub fn parse_school(&self) -> Result<Option<JuristicSchool>, PrayError> {
        self.school.as_deref().map(str::parse).transpose()
    }
}
