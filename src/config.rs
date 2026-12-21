use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::cli::PrayerArgs;
use crate::domain::location::Coordinates;
use crate::domain::options::{CalculationMethod, ColorMode, IconMode, JuristicSchool, TimeFormat};
use crate::error::{PrayError, SecretString};
use crate::location::LocationRequest;

static CONFIG_TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// On-disk TOML configuration file structure (`config.toml`).
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct ConfigFile {
    /// API credentials section.
    #[serde(default)]
    pub api: Option<ApiConfig>,
    /// Default location section.
    #[serde(default)]
    pub location: Option<LocationConfig>,
    /// Display and calculation defaults.
    #[serde(default)]
    pub defaults: Option<DefaultsConfig>,
}

/// `[api]` table in `config.toml`.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct ApiConfig {
    /// IslamicAPI key.
    pub key: Option<String>,
}

/// `[location]` table in `config.toml`.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct LocationConfig {
    /// Fixed latitude.
    pub lat: Option<f64>,
    /// Fixed longitude.
    pub lon: Option<f64>,
    /// Optional human-readable label for fixed coordinates.
    pub label: Option<String>,
    /// City name for geocoding.
    pub city: Option<String>,
    /// Country name or ISO code for geocoding.
    pub country: Option<String>,
}

/// `[defaults]` table in `config.toml`.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct DefaultsConfig {
    /// Calculation method slug or numeric ID.
    pub method: Option<String>,
    /// Juristic school slug (`shafi` / `hanafi`).
    pub school: Option<String>,
    /// Time format (`24h` / `12h`).
    pub time_format: Option<String>,
    /// Icon mode (`auto`, `nerd`, `emoji`, `ascii`, `none`).
    pub icons: Option<String>,
    /// Color mode (`auto`, `always`, `never`).
    pub color: Option<String>,
}

/// Environment variable overrides layered above `config.toml` and below CLI flags.
#[derive(Debug, Default, Clone)]
pub struct EnvConfig {
    /// `ISLAMICAPI_KEY`
    pub api_key: Option<String>,
    /// `PRAY_METHOD`
    pub method: Option<String>,
    /// `PRAY_SCHOOL`
    pub school: Option<String>,
    /// `PRAY_TIME_FORMAT`
    pub time_format: Option<String>,
    /// `PRAY_ICONS`
    pub icons: Option<String>,
    /// `NO_COLOR`
    pub no_color: Option<String>,
    /// `CLICOLOR_FORCE`
    pub clicolor_force: Option<String>,
}

impl EnvConfig {
    /// Reads relevant environment variables from the current process environment.
    pub fn from_env() -> Self {
        let non_empty = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
        Self {
            api_key: non_empty("ISLAMICAPI_KEY"),
            method: non_empty("PRAY_METHOD"),
            school: non_empty("PRAY_SCHOOL"),
            time_format: non_empty("PRAY_TIME_FORMAT"),
            icons: non_empty("PRAY_ICONS"),
            no_color: non_empty("NO_COLOR"),
            clicolor_force: non_empty("CLICOLOR_FORCE"),
        }
    }
}

/// Provenance of a resolved configuration value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigSource {
    /// Supplied via CLI flag.
    Cli,
    /// Supplied via environment variable.
    Env,
    /// Loaded from `config.toml`.
    File,
    /// Built-in default.
    Default,
}

impl fmt::Display for ConfigSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cli => f.write_str("cli"),
            Self::Env => f.write_str("env"),
            Self::File => f.write_str("config"),
            Self::Default => f.write_str("default"),
        }
    }
}

/// Fully merged and validated configuration ready for execution.
#[derive(Debug, Clone)]
pub struct ResolvedConfig {
    /// API key if configured.
    pub api_key: Option<SecretString>,
    /// Where `api_key` came from.
    pub api_key_source: ConfigSource,
    /// Location resolution input derived from CLI/config.
    pub location: LocationRequest,
    /// Calculation method.
    pub method: CalculationMethod,
    /// Where `method` came from.
    pub method_source: ConfigSource,
    /// Juristic school.
    pub school: JuristicSchool,
    /// Where `school` came from.
    pub school_source: ConfigSource,
    /// Clock format.
    pub time_format: TimeFormat,
    /// Where `time_format` came from.
    pub time_format_source: ConfigSource,
    /// Icon mode.
    pub icons: IconMode,
    /// Where `icons` came from.
    pub icons_source: ConfigSource,
    /// Color mode.
    pub color: ColorMode,
    /// Where `color` came from.
    pub color_source: ConfigSource,
}

/// Resolves the default XDG path to `config.toml`.
pub fn default_config_path() -> Result<PathBuf, PrayError> {
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(xdg).join("pray").join("config.toml"));
    }
    let dirs = ProjectDirs::from("", "", "pray").ok_or_else(|| {
        PrayError::Config("could not determine user config directory".to_string())
    })?;
    Ok(dirs.config_dir().join("config.toml"))
}

/// Loads `config.toml` from `path`, returning [`ConfigFile::default`] if absent.
///
/// On Unix, returns an optional warning message if the file is readable by group or others.
pub fn load_config_file(path: &Path) -> Result<(ConfigFile, Option<String>), PrayError> {
    if !path.exists() {
        return Ok((ConfigFile::default(), None));
    }

    let warning = check_unix_permissions(path);
    let raw = fs::read_to_string(path)
        .map_err(|err| PrayError::Config(format!("failed to read `{}`: {err}", path.display())))?;
    let parsed: ConfigFile = toml::from_str(&raw)
        .map_err(|err| PrayError::Config(format!("invalid TOML in `{}`: {err}", path.display())))?;
    Ok((parsed, warning))
}

#[cfg(unix)]
fn check_unix_permissions(path: &Path) -> Option<String> {
    use std::os::unix::fs::PermissionsExt;
    let mode = fs::metadata(path).ok()?.permissions().mode();
    if mode & 0o077 != 0 {
        Some(format!(
            "warning: `{}` is accessible by group or others; run `chmod 600 {}`",
            path.display(),
            path.display()
        ))
    } else {
        None
    }
}

#[cfg(not(unix))]
fn check_unix_permissions(_path: &Path) -> Option<String> {
    None
}

/// Atomically writes `config` to `path`, enforcing `0600` permissions on Unix.
pub fn save_config_file(path: &Path, config: &ConfigFile) -> Result<(), PrayError> {
    let parent = path
        .parent()
        .ok_or_else(|| PrayError::Config("invalid config file path".to_string()))?;
    fs::create_dir_all(parent)?;

    let payload = toml::to_string_pretty(config)
        .map_err(|err| PrayError::Config(format!("failed to serialize config: {err}")))?;

    let seq = CONFIG_TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("config.toml");
    let temp_path = parent.join(format!(".tmp.{}.{seq}.{file_name}", std::process::id()));

    fs::write(&temp_path, payload)?;
    set_owner_only_permissions(&temp_path)?;
    if let Err(err) = fs::rename(&temp_path, path) {
        let _ = fs::remove_file(&temp_path);
        return Err(PrayError::Io(err));
    }
    set_owner_only_permissions(path)?;
    Ok(())
}

#[cfg(unix)]
fn set_owner_only_permissions(path: &Path) -> Result<(), PrayError> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    Ok(())
}

#[cfg(not(unix))]
fn set_owner_only_permissions(_path: &Path) -> Result<(), PrayError> {
    Ok(())
}

/// Merges CLI arguments, environment variables, and `config.toml` in strict precedence order:
/// `CLI > Env > File > Defaults`.
pub fn merge_configs(
    cli: &PrayerArgs,
    env: &EnvConfig,
    file: &ConfigFile,
) -> Result<ResolvedConfig, PrayError> {
    let file_api_key = file
        .api
        .as_ref()
        .and_then(|a| a.key.as_deref())
        .map(str::trim)
        .filter(|v| !v.is_empty());

    let (api_key, api_key_source) =
        if let Some(k) = cli.api_key.as_deref().filter(|v| !v.is_empty()) {
            (Some(SecretString::new(k)), ConfigSource::Cli)
        } else if let Some(k) = env.api_key.as_deref().filter(|v| !v.is_empty()) {
            (Some(SecretString::new(k)), ConfigSource::Env)
        } else if let Some(k) = file_api_key {
            (Some(SecretString::new(k)), ConfigSource::File)
        } else {
            (None, ConfigSource::Default)
        };

    let defaults = file.defaults.as_ref();

    let (method, method_source) = if let Some(m) = cli.parse_method()? {
        (m, ConfigSource::Cli)
    } else if let Some(raw) = env.method.as_deref() {
        (raw.parse()?, ConfigSource::Env)
    } else if let Some(raw) = defaults.and_then(|d| d.method.as_deref()) {
        (
            raw.parse::<CalculationMethod>()
                .map_err(|e| PrayError::Config(e.to_string()))?,
            ConfigSource::File,
        )
    } else {
        (CalculationMethod::default(), ConfigSource::Default)
    };

    let (school, school_source) = if let Some(s) = cli.parse_school()? {
        (s, ConfigSource::Cli)
    } else if let Some(raw) = env.school.as_deref() {
        (raw.parse()?, ConfigSource::Env)
    } else if let Some(raw) = defaults.and_then(|d| d.school.as_deref()) {
        (
            raw.parse::<JuristicSchool>()
                .map_err(|e| PrayError::Config(e.to_string()))?,
            ConfigSource::File,
        )
    } else {
        (JuristicSchool::default(), ConfigSource::Default)
    };

    let (time_format, time_format_source) = if cli.h12 {
        (TimeFormat::H12, ConfigSource::Cli)
    } else if cli.h24 {
        (TimeFormat::H24, ConfigSource::Cli)
    } else if let Some(raw) = env.time_format.as_deref() {
        (raw.parse()?, ConfigSource::Env)
    } else if let Some(raw) = defaults.and_then(|d| d.time_format.as_deref()) {
        (
            raw.parse::<TimeFormat>()
                .map_err(|e| PrayError::Config(e.to_string()))?,
            ConfigSource::File,
        )
    } else {
        (TimeFormat::default(), ConfigSource::Default)
    };

    let (icons, icons_source) = if let Some(mode) = cli.icons {
        (mode, ConfigSource::Cli)
    } else if let Some(raw) = env.icons.as_deref() {
        (raw.parse()?, ConfigSource::Env)
    } else if let Some(raw) = defaults.and_then(|d| d.icons.as_deref()) {
        (
            raw.parse::<IconMode>()
                .map_err(|e| PrayError::Config(e.to_string()))?,
            ConfigSource::File,
        )
    } else {
        (IconMode::default(), ConfigSource::Default)
    };

    let (color, color_source) = if let Some(mode) = cli.color {
        (mode, ConfigSource::Cli)
    } else if let Some(raw) = defaults.and_then(|d| d.color.as_deref()) {
        (
            raw.parse::<ColorMode>()
                .map_err(|e| PrayError::Config(e.to_string()))?,
            ConfigSource::File,
        )
    } else {
        (ColorMode::default(), ConfigSource::Default)
    };

    let location = resolve_location_request(cli, file.location.as_ref())?;

    Ok(ResolvedConfig {
        api_key,
        api_key_source,
        location,
        method,
        method_source,
        school,
        school_source,
        time_format,
        time_format_source,
        icons,
        icons_source,
        color,
        color_source,
    })
}

fn resolve_location_request(
    cli: &PrayerArgs,
    file_loc: Option<&LocationConfig>,
) -> Result<LocationRequest, PrayError> {
    if let Some(coords) = cli.validate_coords()? {
        return Ok(LocationRequest::CliCoords(coords));
    }
    if let Some((city, country)) = cli.validate_city_country()? {
        return Ok(LocationRequest::CliCity { city, country });
    }
    if cli.auto {
        return Ok(LocationRequest::ForceAuto);
    }

    if let Some(loc) = file_loc {
        match (loc.lat, loc.lon) {
            (Some(lat), Some(lon)) => {
                let coords =
                    Coordinates::new(lat, lon).map_err(|err| PrayError::Config(err.to_string()))?;
                return Ok(LocationRequest::ConfigCoords {
                    coords,
                    label: loc.label.clone().filter(|s| !s.trim().is_empty()),
                });
            }
            (Some(_), None) | (None, Some(_)) => {
                return Err(PrayError::Config(
                    "both `location.lat` and `location.lon` must be set together in config.toml"
                        .to_string(),
                ));
            }
            (None, None) => {}
        }

        match (loc.city.as_deref(), loc.country.as_deref()) {
            (Some(city), Some(country)) => {
                let c = city.trim();
                let co = country.trim();
                if c.is_empty() || co.is_empty() {
                    return Err(PrayError::Config(
                        "`location.city` and `location.country` must be non-empty in config.toml"
                            .to_string(),
                    ));
                }
                return Ok(LocationRequest::ConfigCity {
                    city: c.to_string(),
                    country: co.to_string(),
                });
            }
            (Some(_), None) | (None, Some(_)) => {
                return Err(PrayError::Config(
                    "both `location.city` and `location.country` must be set together in config.toml"
                        .to_string(),
                ));
            }
            (None, None) => {}
        }
    }

    Ok(LocationRequest::DefaultAuto)
}

/// Validates and updates a dot-notation key in `config`.
pub fn set_config_key(config: &mut ConfigFile, key: &str, value: &str) -> Result<(), PrayError> {
    let trimmed = value.trim();
    match key {
        "api.key" => {
            if trimmed.is_empty() {
                return Err(PrayError::Validation("`api.key` cannot be empty".into()));
            }
            config.api.get_or_insert_with(Default::default).key = Some(trimmed.to_string());
        }
        "location.lat" => {
            let lat: f64 = trimmed.parse().map_err(|_| {
                PrayError::Validation(format!("invalid latitude `{trimmed}` (expected number)"))
            })?;
            if !lat.is_finite() || !(-90.0..=90.0).contains(&lat) {
                return Err(PrayError::Validation(format!(
                    "latitude {lat} is out of range (expected -90.0..=90.0)"
                )));
            }
            config.location.get_or_insert_with(Default::default).lat = Some(lat);
        }
        "location.lon" => {
            let lon: f64 = trimmed.parse().map_err(|_| {
                PrayError::Validation(format!("invalid longitude `{trimmed}` (expected number)"))
            })?;
            if !lon.is_finite() || !(-180.0..=180.0).contains(&lon) {
                return Err(PrayError::Validation(format!(
                    "longitude {lon} is out of range (expected -180.0..=180.0)"
                )));
            }
            config.location.get_or_insert_with(Default::default).lon = Some(lon);
        }
        "location.label" => {
            config.location.get_or_insert_with(Default::default).label = Some(trimmed.to_string());
        }
        "location.city" => {
            if trimmed.is_empty() {
                return Err(PrayError::Validation(
                    "`location.city` cannot be empty".into(),
                ));
            }
            config.location.get_or_insert_with(Default::default).city = Some(trimmed.to_string());
        }
        "location.country" => {
            if trimmed.is_empty() {
                return Err(PrayError::Validation(
                    "`location.country` cannot be empty".into(),
                ));
            }
            config.location.get_or_insert_with(Default::default).country =
                Some(trimmed.to_string());
        }
        "defaults.method" => {
            let method: CalculationMethod = trimmed.parse()?;
            config.defaults.get_or_insert_with(Default::default).method = Some(method.slug());
        }
        "defaults.school" => {
            let school: JuristicSchool = trimmed.parse()?;
            config.defaults.get_or_insert_with(Default::default).school =
                Some(school.slug().to_string());
        }
        "defaults.time_format" => {
            let fmt: TimeFormat = trimmed.parse()?;
            config
                .defaults
                .get_or_insert_with(Default::default)
                .time_format = Some(fmt.slug().to_string());
        }
        "defaults.icons" => {
            let mode: IconMode = trimmed.parse()?;
            config.defaults.get_or_insert_with(Default::default).icons =
                Some(mode.slug().to_string());
        }
        "defaults.color" => {
            let mode: ColorMode = trimmed.parse()?;
            config.defaults.get_or_insert_with(Default::default).color =
                Some(mode.slug().to_string());
        }
        _ => {
            return Err(PrayError::Validation(format!(
                "unknown configuration key `{key}`. Valid keys: api.key, location.{{lat,lon,label,city,country}}, defaults.{{method,school,time_format,icons,color}}"
            )));
        }
    }
    Ok(())
}

/// Removes a dot-notation key from `config`.
pub fn unset_config_key(config: &mut ConfigFile, key: &str) -> Result<(), PrayError> {
    match key {
        "api.key" => {
            if let Some(api) = config.api.as_mut() {
                api.key = None;
            }
        }
        "location.lat" => {
            if let Some(loc) = config.location.as_mut() {
                loc.lat = None;
            }
        }
        "location.lon" => {
            if let Some(loc) = config.location.as_mut() {
                loc.lon = None;
            }
        }
        "location.label" => {
            if let Some(loc) = config.location.as_mut() {
                loc.label = None;
            }
        }
        "location.city" => {
            if let Some(loc) = config.location.as_mut() {
                loc.city = None;
            }
        }
        "location.country" => {
            if let Some(loc) = config.location.as_mut() {
                loc.country = None;
            }
        }
        "defaults.method" => {
            if let Some(def) = config.defaults.as_mut() {
                def.method = None;
            }
        }
        "defaults.school" => {
            if let Some(def) = config.defaults.as_mut() {
                def.school = None;
            }
        }
        "defaults.time_format" => {
            if let Some(def) = config.defaults.as_mut() {
                def.time_format = None;
            }
        }
        "defaults.icons" => {
            if let Some(def) = config.defaults.as_mut() {
                def.icons = None;
            }
        }
        "defaults.color" => {
            if let Some(def) = config.defaults.as_mut() {
                def.color = None;
            }
        }
        _ => {
            return Err(PrayError::Validation(format!(
                "unknown configuration key `{key}`"
            )));
        }
    }
    Ok(())
}

/// Formats effective merged configuration for `pray config show`.
pub fn format_resolved_config(cfg: &ResolvedConfig, reveal_key: bool) -> String {
    let mut out = String::new();
    out.push_str("[api]\n");
    let key_display = match &cfg.api_key {
        Some(secret) if reveal_key => secret.expose().to_string(),
        Some(secret) => secret.masked(),
        None => "(unset)".to_string(),
    };
    out.push_str(&format!(
        "  key         = {key_display}  ({})\n",
        cfg.api_key_source
    ));

    out.push_str("\n[location]\n");
    match &cfg.location {
        LocationRequest::CliCoords(c) => {
            out.push_str(&format!("  coords      = {}  (cli)\n", c.label()));
        }
        LocationRequest::CliCity { city, country } => {
            out.push_str(&format!("  city        = {city}, {country}  (cli)\n"));
        }
        LocationRequest::ForceAuto => {
            out.push_str("  mode        = auto-detect IP  (cli --auto)\n");
        }
        LocationRequest::ConfigCoords { coords, label } => {
            let display = label.clone().unwrap_or_else(|| coords.label());
            out.push_str(&format!(
                "  coords      = {display} ({})  (config)\n",
                coords.label()
            ));
        }
        LocationRequest::ConfigCity { city, country } => {
            out.push_str(&format!("  city        = {city}, {country}  (config)\n"));
        }
        LocationRequest::DefaultAuto => {
            out.push_str("  mode        = auto-detect IP  (default)\n");
        }
    }

    out.push_str("\n[defaults]\n");
    out.push_str(&format!(
        "  method      = {}  ({})\n",
        cfg.method.slug(),
        cfg.method_source
    ));
    out.push_str(&format!(
        "  school      = {}  ({})\n",
        cfg.school.slug(),
        cfg.school_source
    ));
    out.push_str(&format!(
        "  time_format = {}  ({})\n",
        cfg.time_format.slug(),
        cfg.time_format_source
    ));
    out.push_str(&format!(
        "  icons       = {}  ({})\n",
        cfg.icons.slug(),
        cfg.icons_source
    ));
    out.push_str(&format!(
        "  color       = {}  ({})\n",
        cfg.color.slug(),
        cfg.color_source
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;
    use tempfile::TempDir;

    fn parse_args(args: &[&str]) -> PrayerArgs {
        crate::cli::Cli::try_parse_from(args).expect("parse").prayer
    }

    #[test]
    fn precedence_cli_over_env_over_file_over_default() {
        let mut file = ConfigFile::default();
        set_config_key(&mut file, "api.key", "filekey1234").expect("set key");
        set_config_key(&mut file, "defaults.method", "egypt").expect("set method");
        set_config_key(&mut file, "defaults.school", "hanafi").expect("set school");
        set_config_key(&mut file, "defaults.time_format", "12h").expect("set fmt");

        let env = EnvConfig {
            api_key: Some("envkey5678".into()),
            method: Some("isna".into()),
            school: None,
            time_format: None,
            icons: Some("emoji".into()),
            no_color: None,
            clicolor_force: None,
        };

        let cli = parse_args(&["pray", "--method", "makkah"]);
        let resolved = merge_configs(&cli, &env, &file).expect("merge");

        assert_eq!(
            resolved.api_key.as_ref().map(SecretString::expose),
            Some("envkey5678")
        );
        assert_eq!(resolved.api_key_source, ConfigSource::Env);
        assert_eq!(resolved.method, CalculationMethod::Makkah);
        assert_eq!(resolved.method_source, ConfigSource::Cli);
        assert_eq!(resolved.school, JuristicSchool::Hanafi);
        assert_eq!(resolved.school_source, ConfigSource::File);
        assert_eq!(resolved.time_format, TimeFormat::H12);
        assert_eq!(resolved.time_format_source, ConfigSource::File);
        assert_eq!(resolved.icons, IconMode::Emoji);
        assert_eq!(resolved.icons_source, ConfigSource::Env);
        assert_eq!(resolved.color, ColorMode::Auto);
        assert_eq!(resolved.color_source, ConfigSource::Default);
    }

    #[test]
    fn partial_location_in_config_fails_with_config_error() {
        let mut file = ConfigFile::default();
        set_config_key(&mut file, "location.lat", "51.5").expect("set lat");
        let cli = parse_args(&["pray"]);
        let err = merge_configs(&cli, &EnvConfig::default(), &file).expect_err("should fail");
        assert!(matches!(err, PrayError::Config(_)));
    }

    #[test]
    fn unknown_key_returns_validation_error() {
        let mut file = ConfigFile::default();
        let err = set_config_key(&mut file, "defaults.bogus", "x").expect_err("should fail");
        assert!(matches!(err, PrayError::Validation(_)));
    }

    #[test]
    fn config_show_masks_key_unless_revealed() {
        let mut file = ConfigFile::default();
        set_config_key(&mut file, "api.key", "supersecret9999").expect("set key");
        let cli = parse_args(&["pray"]);
        let resolved = merge_configs(&cli, &EnvConfig::default(), &file).expect("merge");

        let masked = format_resolved_config(&resolved, false);
        assert!(masked.contains("****9999"));
        assert!(!masked.contains("supersecret9999"));

        let revealed = format_resolved_config(&resolved, true);
        assert!(revealed.contains("supersecret9999"));
    }

    #[cfg(unix)]
    #[test]
    fn save_config_sets_0600_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let dir = TempDir::new().expect("tempdir");
        let path = dir.path().join("pray/config.toml");
        let mut cfg = ConfigFile::default();
        set_config_key(&mut cfg, "api.key", "testkey1234").expect("set key");

        save_config_file(&path, &cfg).expect("save");
        let mode = fs::metadata(&path).expect("meta").permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
}
