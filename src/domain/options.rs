use std::fmt;
use std::str::FromStr;

use clap::ValueEnum;
use serde::{Deserialize, Serialize};

use crate::error::PrayError;

/// Astronomical calculation method for prayer times.
///
/// Accepts either a case-insensitive slug (e.g., `"mwl"`, `"isna"`) or a
/// supported numeric method ID.
///
/// # Examples
///
/// ```
/// use pray::domain::options::CalculationMethod;
///
/// let m: CalculationMethod = "isna".parse().expect("valid method");
/// assert_eq!(m.method_id(), 2);
/// assert_eq!(m.short_label(), "ISNA");
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CalculationMethod {
    /// Shia Ithna-Ashari (Leva Institute, Qum) — ID 0.
    Jafari,
    /// University of Islamic Sciences, Karachi — ID 1.
    Karachi,
    /// Islamic Society of North America — ID 2.
    Isna,
    /// Muslim World League — ID 3 (default).
    #[default]
    Mwl,
    /// Umm Al-Qura University, Makkah — ID 4.
    Makkah,
    /// Egyptian General Authority of Survey — ID 5.
    Egypt,
    /// Institute of Geophysics, University of Tehran — ID 7.
    Tehran,
    /// Gulf Region — ID 8.
    Gulf,
    /// Kuwait — ID 9.
    Kuwait,
    /// Qatar — ID 10.
    Qatar,
    /// Majlis Ugama Islam Singapura — ID 11.
    Singapore,
    /// Union des Organisations Islamiques de France — ID 12.
    France,
    /// Diyanet Isleri Baskanligi — ID 13.
    Turkey,
    /// Spiritual Administration of Muslims of Russia — ID 14.
    Russia,
    /// Moonsighting Committee Worldwide — ID 15.
    Moonsighting,
    /// Dubai — ID 16.
    Dubai,
    /// JAKIM (Malaysia) — ID 17.
    Jakim,
    /// Tunisia — ID 18.
    Tunisia,
    /// Algeria — ID 19.
    Algeria,
    /// KEMENAG (Indonesia) — ID 20.
    Kemenag,
    /// Morocco — ID 21.
    Morocco,
    /// Comunidade Islamica de Lisboa — ID 22.
    Portugal,
    /// Ministry of Awqaf, Jordan — ID 23.
    Jordan,
}

impl CalculationMethod {
    /// All supported calculation methods in numeric ID order.
    pub const ALL: [Self; 23] = [
        Self::Jafari,
        Self::Karachi,
        Self::Isna,
        Self::Mwl,
        Self::Makkah,
        Self::Egypt,
        Self::Tehran,
        Self::Gulf,
        Self::Kuwait,
        Self::Qatar,
        Self::Singapore,
        Self::France,
        Self::Turkey,
        Self::Russia,
        Self::Moonsighting,
        Self::Dubai,
        Self::Jakim,
        Self::Tunisia,
        Self::Algeria,
        Self::Kemenag,
        Self::Morocco,
        Self::Portugal,
        Self::Jordan,
    ];

    /// Returns the numeric method ID (compatible with standard MWL/ISNA/AlAdhan numbering).
    pub fn method_id(&self) -> u16 {
        match self {
            Self::Jafari => 0,
            Self::Karachi => 1,
            Self::Isna => 2,
            Self::Mwl => 3,
            Self::Makkah => 4,
            Self::Egypt => 5,
            Self::Tehran => 7,
            Self::Gulf => 8,
            Self::Kuwait => 9,
            Self::Qatar => 10,
            Self::Singapore => 11,
            Self::France => 12,
            Self::Turkey => 13,
            Self::Russia => 14,
            Self::Moonsighting => 15,
            Self::Dubai => 16,
            Self::Jakim => 17,
            Self::Tunisia => 18,
            Self::Algeria => 19,
            Self::Kemenag => 20,
            Self::Morocco => 21,
            Self::Portugal => 22,
            Self::Jordan => 23,
        }
    }

    /// Maps a numeric method ID to a supported variant, returning `None` if unknown.
    pub fn from_id(id: u16) -> Option<Self> {
        match id {
            0 => Some(Self::Jafari),
            1 => Some(Self::Karachi),
            2 => Some(Self::Isna),
            3 => Some(Self::Mwl),
            4 => Some(Self::Makkah),
            5 => Some(Self::Egypt),
            7 => Some(Self::Tehran),
            8 => Some(Self::Gulf),
            9 => Some(Self::Kuwait),
            10 => Some(Self::Qatar),
            11 => Some(Self::Singapore),
            12 => Some(Self::France),
            13 => Some(Self::Turkey),
            14 => Some(Self::Russia),
            15 => Some(Self::Moonsighting),
            16 => Some(Self::Dubai),
            17 => Some(Self::Jakim),
            18 => Some(Self::Tunisia),
            19 => Some(Self::Algeria),
            20 => Some(Self::Kemenag),
            21 => Some(Self::Morocco),
            22 => Some(Self::Portugal),
            23 => Some(Self::Jordan),
            _ => None,
        }
    }

    /// Returns the canonical lowercase slug.
    pub fn slug(&self) -> &'static str {
        match self {
            Self::Jafari => "jafari",
            Self::Karachi => "karachi",
            Self::Isna => "isna",
            Self::Mwl => "mwl",
            Self::Makkah => "makkah",
            Self::Egypt => "egypt",
            Self::Tehran => "tehran",
            Self::Gulf => "gulf",
            Self::Kuwait => "kuwait",
            Self::Qatar => "qatar",
            Self::Singapore => "singapore",
            Self::France => "france",
            Self::Turkey => "turkey",
            Self::Russia => "russia",
            Self::Moonsighting => "moonsighting",
            Self::Dubai => "dubai",
            Self::Jakim => "jakim",
            Self::Tunisia => "tunisia",
            Self::Algeria => "algeria",
            Self::Kemenag => "kemenag",
            Self::Morocco => "morocco",
            Self::Portugal => "portugal",
            Self::Jordan => "jordan",
        }
    }

    /// Returns a concise human-readable label for headers.
    pub fn short_label(&self) -> &'static str {
        match self {
            Self::Jafari => "Jafari",
            Self::Karachi => "Karachi",
            Self::Isna => "ISNA",
            Self::Mwl => "MWL",
            Self::Makkah => "Makkah",
            Self::Egypt => "Egypt",
            Self::Tehran => "Tehran",
            Self::Gulf => "Gulf",
            Self::Kuwait => "Kuwait",
            Self::Qatar => "Qatar",
            Self::Singapore => "Singapore",
            Self::France => "France",
            Self::Turkey => "Turkey",
            Self::Russia => "Russia",
            Self::Moonsighting => "Moonsighting",
            Self::Dubai => "Dubai",
            Self::Jakim => "JAKIM",
            Self::Tunisia => "Tunisia",
            Self::Algeria => "Algeria",
            Self::Kemenag => "KEMENAG",
            Self::Morocco => "Morocco",
            Self::Portugal => "Portugal",
            Self::Jordan => "Jordan",
        }
    }
}

impl FromStr for CalculationMethod {
    type Err = PrayError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let normalized = s.trim().to_ascii_lowercase();
        if let Ok(id) = normalized.parse::<u16>() {
            return Self::from_id(id).ok_or_else(|| {
                PrayError::Validation(format!(
                    "unknown calculation method ID `{id}`; supported IDs are 0-5 and 7-23 (e.g., 3 for mwl, 2 for isna)"
                ))
            });
        }
        match normalized.as_str() {
            "jafari" => Ok(Self::Jafari),
            "karachi" => Ok(Self::Karachi),
            "isna" => Ok(Self::Isna),
            "mwl" => Ok(Self::Mwl),
            "makkah" => Ok(Self::Makkah),
            "egypt" => Ok(Self::Egypt),
            "tehran" => Ok(Self::Tehran),
            "gulf" => Ok(Self::Gulf),
            "kuwait" => Ok(Self::Kuwait),
            "qatar" => Ok(Self::Qatar),
            "singapore" => Ok(Self::Singapore),
            "france" => Ok(Self::France),
            "turkey" => Ok(Self::Turkey),
            "russia" => Ok(Self::Russia),
            "moonsighting" => Ok(Self::Moonsighting),
            "dubai" => Ok(Self::Dubai),
            "jakim" => Ok(Self::Jakim),
            "tunisia" => Ok(Self::Tunisia),
            "algeria" => Ok(Self::Algeria),
            "kemenag" => Ok(Self::Kemenag),
            "morocco" => Ok(Self::Morocco),
            "portugal" => Ok(Self::Portugal),
            "jordan" => Ok(Self::Jordan),
            _ => Err(PrayError::Validation(format!(
                "unknown calculation method `{s}`; expected a known slug (e.g., mwl, isna, makkah, egypt, karachi) or numeric ID (0-5, 7-23)"
            ))),
        }
    }
}

impl fmt::Display for CalculationMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.slug())
    }
}

/// Juristic school (*Madhhab*) governing Asr shadow length.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JuristicSchool {
    /// Shafi / Standard (shadow factor 1.0).
    #[default]
    Shafi,
    /// Hanafi (shadow factor 2.0).
    Hanafi,
}

impl JuristicSchool {
    /// Returns the shadow-length multiplier used for Asr calculation.
    pub fn shadow_factor(&self) -> f64 {
        match self {
            Self::Shafi => 1.0,
            Self::Hanafi => 2.0,
        }
    }

    /// Lowercase configuration slug.
    pub fn slug(&self) -> &'static str {
        match self {
            Self::Shafi => "shafi",
            Self::Hanafi => "hanafi",
        }
    }
}

impl FromStr for JuristicSchool {
    type Err = PrayError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "shafi" | "standard" => Ok(Self::Shafi),
            "hanafi" => Ok(Self::Hanafi),
            _ => Err(PrayError::Validation(format!(
                "unknown juristic school `{s}`; expected `shafi` (or `standard`) or `hanafi`"
            ))),
        }
    }
}

impl fmt::Display for JuristicSchool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Shafi => f.write_str("Shafi"),
            Self::Hanafi => f.write_str("Hanafi"),
        }
    }
}

/// Rule used to estimate Fajr and Isha when twilight angles cannot be satisfied at high latitudes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
pub enum HighLatitudeRule {
    /// Divide the night using `angle / 60` (default).
    #[default]
    AngleBased,
    /// Cap Fajr and Isha at the midpoint of the night.
    MiddleOfNight,
    /// Cap Fajr and Isha at one-seventh of the night before sunrise / after sunset.
    OneSeventh,
    /// Disable high-latitude adjustments unless the sun never reaches the twilight angle.
    None,
}

impl HighLatitudeRule {
    /// Lowercase configuration slug.
    pub fn slug(&self) -> &'static str {
        match self {
            Self::AngleBased => "angle-based",
            Self::MiddleOfNight => "middle-of-night",
            Self::OneSeventh => "one-seventh",
            Self::None => "none",
        }
    }
}

impl FromStr for HighLatitudeRule {
    type Err = PrayError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "angle-based" => Ok(Self::AngleBased),
            "middle-of-night" => Ok(Self::MiddleOfNight),
            "one-seventh" => Ok(Self::OneSeventh),
            "none" => Ok(Self::None),
            _ => Err(PrayError::Validation(format!(
                "invalid high-latitude rule `{s}`; expected `angle-based`, `middle-of-night`, `one-seventh`, or `none`"
            ))),
        }
    }
}

impl fmt::Display for HighLatitudeRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.slug())
    }
}

/// Per-prayer minute offsets applied after astronomical calculation (`-60..=60`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrayerTune {
    /// Minute offset for Fajr.
    pub fajr: i16,
    /// Minute offset for Sunrise.
    pub sunrise: i16,
    /// Minute offset for Dhuhr.
    pub dhuhr: i16,
    /// Minute offset for Asr.
    pub asr: i16,
    /// Minute offset for Maghrib.
    pub maghrib: i16,
    /// Minute offset for Isha.
    pub isha: i16,
}

impl PrayerTune {
    /// Validates a single per-prayer minute offset (`-60..=60`).
    pub fn validate_offset(minutes: i16) -> Result<i16, PrayError> {
        if (-60..=60).contains(&minutes) {
            Ok(minutes)
        } else {
            Err(PrayError::Validation(format!(
                "tune offset {minutes} is out of range (expected -60..=60 minutes)"
            )))
        }
    }

    /// Returns `true` when every minute offset is zero.
    pub fn is_zero(&self) -> bool {
        self.fajr == 0
            && self.sunrise == 0
            && self.dhuhr == 0
            && self.asr == 0
            && self.maghrib == 0
            && self.isha == 0
    }
}

/// Source for resolving the displayed Hijri calendar date.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
pub enum HijriSource {
    /// Fetch moonsighting-adjusted Hijri calendar from AlAdhan (30-day cache, offline fallback).
    #[default]
    Aladhan,
    /// Pure local tabular Hijri calculation with optional `hijri_shift` (zero HTTP).
    Local,
}

impl HijriSource {
    /// Lowercase configuration slug.
    pub fn slug(&self) -> &'static str {
        match self {
            Self::Aladhan => "aladhan",
            Self::Local => "local",
        }
    }
}

impl FromStr for HijriSource {
    type Err = PrayError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "aladhan" => Ok(Self::Aladhan),
            "local" => Ok(Self::Local),
            _ => Err(PrayError::Validation(format!(
                "invalid hijri source `{s}`; expected `aladhan` or `local`"
            ))),
        }
    }
}

impl fmt::Display for HijriSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.slug())
    }
}

/// Validates a Hijri date adjustment in days (`-2..=+2`).
pub fn validate_hijri_shift(days: i8) -> Result<i8, PrayError> {
    if (-2..=2).contains(&days) {
        Ok(days)
    } else {
        Err(PrayError::Validation(format!(
            "hijri shift {days} is out of range (expected -2..=+2 days)"
        )))
    }
}

/// Clock format for displayed prayer times.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeFormat {
    /// 24-hour format (`HH:MM`).
    #[default]
    H24,
    /// 12-hour format with AM/PM (`h:MM AM`).
    H12,
}

impl TimeFormat {
    /// Lowercase configuration slug.
    pub fn slug(&self) -> &'static str {
        match self {
            Self::H24 => "24h",
            Self::H12 => "12h",
        }
    }
}

impl FromStr for TimeFormat {
    type Err = PrayError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "24h" => Ok(Self::H24),
            "12h" => Ok(Self::H12),
            _ => Err(PrayError::Validation(format!(
                "invalid time format `{s}`; expected `24h` or `12h`"
            ))),
        }
    }
}

impl fmt::Display for TimeFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.slug())
    }
}

/// User-selectable icon mode (including TTY-aware `auto`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
pub enum IconMode {
    /// Nerd Font on interactive TTY, `ascii` when piped.
    #[default]
    Auto,
    /// Nerd Font v3 Material Design Icons glyphs.
    Nerd,
    /// Unicode emoji icons.
    Emoji,
    /// Plain ASCII labels.
    Ascii,
    /// Omit icons entirely.
    None,
}

impl IconMode {
    /// Lowercase configuration slug.
    pub fn slug(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Nerd => "nerd",
            Self::Emoji => "emoji",
            Self::Ascii => "ascii",
            Self::None => "none",
        }
    }
}

impl FromStr for IconMode {
    type Err = PrayError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "auto" => Ok(Self::Auto),
            "nerd" => Ok(Self::Nerd),
            "emoji" => Ok(Self::Emoji),
            "ascii" => Ok(Self::Ascii),
            "none" => Ok(Self::None),
            _ => Err(PrayError::Validation(format!(
                "invalid icon mode `{s}`; expected `auto`, `nerd`, `emoji`, `ascii`, or `none`"
            ))),
        }
    }
}

impl fmt::Display for IconMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.slug())
    }
}

/// Concrete icon set selected after resolving [`IconMode::Auto`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectiveIconMode {
    /// Nerd Font v3 glyphs.
    Nerd,
    /// Unicode emojis.
    Emoji,
    /// Plain ASCII markers.
    Ascii,
    /// No icons.
    None,
}

/// Terminal ANSI color policy.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
pub enum ColorMode {
    /// Respect `NO_COLOR`, `CLICOLOR_FORCE`, and TTY detection.
    #[default]
    Auto,
    /// Always emit ANSI color escapes.
    Always,
    /// Never emit ANSI color escapes.
    Never,
}

impl ColorMode {
    /// Lowercase configuration slug.
    pub fn slug(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Always => "always",
            Self::Never => "never",
        }
    }
}

impl FromStr for ColorMode {
    type Err = PrayError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "auto" => Ok(Self::Auto),
            "always" => Ok(Self::Always),
            "never" => Ok(Self::Never),
            _ => Err(PrayError::Validation(format!(
                "invalid color mode `{s}`; expected `auto`, `always`, or `never`"
            ))),
        }
    }
}

impl fmt::Display for ColorMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.slug())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_methods_by_slug_and_rejects_unknown_ids() {
        assert_eq!(
            "MWL".parse::<CalculationMethod>().expect("mwl").method_id(),
            3
        );
        assert_eq!(
            "2".parse::<CalculationMethod>().expect("id 2"),
            CalculationMethod::Isna
        );
        assert!("6".parse::<CalculationMethod>().is_err());
        assert!("99".parse::<CalculationMethod>().is_err());
        assert!("bogus".parse::<CalculationMethod>().is_err());
    }

    #[test]
    fn school_shadow_factors() {
        assert_eq!(
            "shafi"
                .parse::<JuristicSchool>()
                .expect("shafi")
                .shadow_factor(),
            1.0
        );
        assert_eq!(
            "standard"
                .parse::<JuristicSchool>()
                .expect("standard")
                .shadow_factor(),
            1.0
        );
        assert_eq!(
            "hanafi"
                .parse::<JuristicSchool>()
                .expect("hanafi")
                .shadow_factor(),
            2.0
        );
        assert!("maliki".parse::<JuristicSchool>().is_err());
    }

    #[test]
    fn high_lat_rule_round_trips() {
        for rule in [
            HighLatitudeRule::AngleBased,
            HighLatitudeRule::MiddleOfNight,
            HighLatitudeRule::OneSeventh,
            HighLatitudeRule::None,
        ] {
            assert_eq!(
                rule.slug().parse::<HighLatitudeRule>().expect("parse"),
                rule
            );
        }
        assert!("invalid".parse::<HighLatitudeRule>().is_err());
    }

    #[test]
    fn tune_and_hijri_shift_bounds() {
        assert!(PrayerTune::validate_offset(-60).is_ok());
        assert!(PrayerTune::validate_offset(60).is_ok());
        assert!(PrayerTune::validate_offset(-61).is_err());
        assert!(PrayerTune::validate_offset(61).is_err());

        assert!(validate_hijri_shift(-2).is_ok());
        assert!(validate_hijri_shift(2).is_ok());
        assert!(validate_hijri_shift(-3).is_err());
        assert!(validate_hijri_shift(3).is_err());
    }

    #[test]
    fn hijri_source_round_trips() {
        assert_eq!(
            "aladhan".parse::<HijriSource>().expect("aladhan"),
            HijriSource::Aladhan
        );
        assert_eq!(
            "LOCAL".parse::<HijriSource>().expect("local"),
            HijriSource::Local
        );
        assert_eq!(HijriSource::Aladhan.slug(), "aladhan");
        assert_eq!(HijriSource::Local.slug(), "local");
        assert!("invalid".parse::<HijriSource>().is_err());
    }
}
