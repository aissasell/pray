use std::fmt;
use std::str::FromStr;

use clap::ValueEnum;
use serde::{Deserialize, Serialize};

use crate::error::PrayError;

/// Astronomical calculation method for prayer times.
///
/// Accepts either a case-insensitive slug (e.g., `"mwl"`, `"isna"`) or a
/// numeric method ID supported by IslamicAPI.
///
/// # Examples
///
/// ```
/// use pray::domain::options::CalculationMethod;
///
/// let m: CalculationMethod = "isna".parse().expect("valid method");
/// assert_eq!(m.api_id(), 2);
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
    /// Raw numeric method ID passed directly to IslamicAPI.
    Custom(u16),
}

impl CalculationMethod {
    /// Returns the numeric method ID expected by IslamicAPI.
    pub fn api_id(&self) -> u16 {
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
            Self::Custom(id) => *id,
        }
    }

    /// Maps a numeric method ID to a known variant, falling back to [`Self::Custom`].
    pub fn from_id(id: u16) -> Self {
        match id {
            0 => Self::Jafari,
            1 => Self::Karachi,
            2 => Self::Isna,
            3 => Self::Mwl,
            4 => Self::Makkah,
            5 => Self::Egypt,
            7 => Self::Tehran,
            8 => Self::Gulf,
            9 => Self::Kuwait,
            10 => Self::Qatar,
            11 => Self::Singapore,
            12 => Self::France,
            13 => Self::Turkey,
            14 => Self::Russia,
            15 => Self::Moonsighting,
            16 => Self::Dubai,
            17 => Self::Jakim,
            18 => Self::Tunisia,
            19 => Self::Algeria,
            20 => Self::Kemenag,
            21 => Self::Morocco,
            22 => Self::Portugal,
            23 => Self::Jordan,
            other => Self::Custom(other),
        }
    }

    /// Returns the canonical lowercase slug (or numeric string for [`Self::Custom`]).
    pub fn slug(&self) -> String {
        match self {
            Self::Jafari => "jafari".to_string(),
            Self::Karachi => "karachi".to_string(),
            Self::Isna => "isna".to_string(),
            Self::Mwl => "mwl".to_string(),
            Self::Makkah => "makkah".to_string(),
            Self::Egypt => "egypt".to_string(),
            Self::Tehran => "tehran".to_string(),
            Self::Gulf => "gulf".to_string(),
            Self::Kuwait => "kuwait".to_string(),
            Self::Qatar => "qatar".to_string(),
            Self::Singapore => "singapore".to_string(),
            Self::France => "france".to_string(),
            Self::Turkey => "turkey".to_string(),
            Self::Russia => "russia".to_string(),
            Self::Moonsighting => "moonsighting".to_string(),
            Self::Dubai => "dubai".to_string(),
            Self::Jakim => "jakim".to_string(),
            Self::Tunisia => "tunisia".to_string(),
            Self::Algeria => "algeria".to_string(),
            Self::Kemenag => "kemenag".to_string(),
            Self::Morocco => "morocco".to_string(),
            Self::Portugal => "portugal".to_string(),
            Self::Jordan => "jordan".to_string(),
            Self::Custom(id) => id.to_string(),
        }
    }

    /// Returns a concise human-readable label for headers.
    pub fn short_label(&self) -> String {
        match self {
            Self::Jafari => "Jafari".to_string(),
            Self::Karachi => "Karachi".to_string(),
            Self::Isna => "ISNA".to_string(),
            Self::Mwl => "MWL".to_string(),
            Self::Makkah => "Makkah".to_string(),
            Self::Egypt => "Egypt".to_string(),
            Self::Tehran => "Tehran".to_string(),
            Self::Gulf => "Gulf".to_string(),
            Self::Kuwait => "Kuwait".to_string(),
            Self::Qatar => "Qatar".to_string(),
            Self::Singapore => "Singapore".to_string(),
            Self::France => "France".to_string(),
            Self::Turkey => "Turkey".to_string(),
            Self::Russia => "Russia".to_string(),
            Self::Moonsighting => "Moonsighting".to_string(),
            Self::Dubai => "Dubai".to_string(),
            Self::Jakim => "JAKIM".to_string(),
            Self::Tunisia => "Tunisia".to_string(),
            Self::Algeria => "Algeria".to_string(),
            Self::Kemenag => "KEMENAG".to_string(),
            Self::Morocco => "Morocco".to_string(),
            Self::Portugal => "Portugal".to_string(),
            Self::Jordan => "Jordan".to_string(),
            Self::Custom(id) => format!("Method {id}"),
        }
    }
}

impl FromStr for CalculationMethod {
    type Err = PrayError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let normalized = s.trim().to_ascii_lowercase();
        if let Ok(id) = normalized.parse::<u16>() {
            return Ok(Self::from_id(id));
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
                "unknown calculation method `{s}`; expected a known slug (e.g., mwl, isna, makkah, egypt, karachi) or numeric ID"
            ))),
        }
    }
}

impl fmt::Display for CalculationMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.slug())
    }
}

/// Juristic school (*Madhhab*) governing Asr shadow length.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JuristicSchool {
    /// Shafi / Standard (shadow factor 1) — IslamicAPI `school=1`.
    #[default]
    Shafi,
    /// Hanafi (shadow factor 2) — IslamicAPI `school=2`.
    Hanafi,
}

impl JuristicSchool {
    /// Numeric value expected by `https://islamicapi.com/api/v1/prayer-time/`.
    pub fn api_id(&self) -> u8 {
        match self {
            Self::Shafi => 1,
            Self::Hanafi => 2,
        }
    }

    /// Lowercase configuration/cache slug.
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
    fn parses_methods_by_slug_and_id() {
        assert_eq!("MWL".parse::<CalculationMethod>().expect("mwl").api_id(), 3);
        assert_eq!(
            "2".parse::<CalculationMethod>().expect("id 2"),
            CalculationMethod::Isna
        );
        assert_eq!(
            "99".parse::<CalculationMethod>().expect("custom"),
            CalculationMethod::Custom(99)
        );
        assert!("bogus".parse::<CalculationMethod>().is_err());
    }

    #[test]
    fn school_maps_to_verified_api_ids() {
        assert_eq!(
            "shafi".parse::<JuristicSchool>().expect("shafi").api_id(),
            1
        );
        assert_eq!(
            "standard"
                .parse::<JuristicSchool>()
                .expect("standard")
                .api_id(),
            1
        );
        assert_eq!(
            "hanafi".parse::<JuristicSchool>().expect("hanafi").api_id(),
            2
        );
        assert!("maliki".parse::<JuristicSchool>().is_err());
    }
}
