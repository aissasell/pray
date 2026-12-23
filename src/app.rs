use std::io::{BufRead, Write};
use std::path::Path;

use chrono::{DateTime, NaiveDate};

use crate::api::{IslamicApiClient, PrayerProvider};
use crate::cache::{prayer_cache_key, CacheLookup, CacheStore, PRAYER_TTL_SECS};
use crate::cli::{CacheAction, Cli, Commands, ConfigAction, PrayerArgs};
use crate::clock::Clock;
use crate::config::{
    format_resolved_config, load_config_file, merge_configs, save_config_file, set_config_key,
    unset_config_key, ConfigFile, EnvConfig,
};
use crate::domain::location::Coordinates;
use crate::domain::options::{CalculationMethod, IconMode, JuristicSchool, TimeFormat};
use crate::domain::prayer::PrayerSchedule;
use crate::domain::schedule::{
    compute_next_prayer, is_after_isha, local_today, resolve_timezone, ScheduleView,
};
use crate::error::{missing_api_key_error, PrayError, API_KEY_DASHBOARD_URL};
use crate::http::HttpClient;
use crate::location::geocoder::OpenMeteoGeocoder;
use crate::location::ip::IpWhoIsLocator;
use crate::location::LocationResolver;
use crate::render::icons::resolve_icon_mode;
use crate::render::theme::resolve_use_color;
use crate::render::{render_oneline, render_schedule, RenderOptions};

/// Cached prayer schedule lookup result.
#[derive(Debug, Clone)]
pub struct FetchedSchedule {
    /// Retrieved schedule.
    pub schedule: PrayerSchedule,
    /// `true` if returned via offline stale-cache fallback.
    pub is_stale: bool,
}

/// Fetches daily prayer schedules with versioned caching and automatic stale-cache fallback.
pub struct PrayerService<'a, P: PrayerProvider, C: CacheStore, K: Clock> {
    provider: &'a P,
    cache: &'a C,
    clock: &'a K,
}

impl<'a, P: PrayerProvider, C: CacheStore, K: Clock> PrayerService<'a, P, C, K> {
    /// Creates a new [`PrayerService`].
    pub fn new(provider: &'a P, cache: &'a C, clock: &'a K) -> Self {
        Self {
            provider,
            cache,
            clock,
        }
    }

    /// Retrieves a schedule for `(coords, date, method, school)`.
    ///
    /// When `no_cache` is `false`, returns fresh cache immediately, falls back to stale cache
    /// on transient errors (`Network`, `429`, `5xx`), and never falls back on auth/config errors.
    pub fn get_schedule(
        &self,
        coords: Coordinates,
        date: NaiveDate,
        method: CalculationMethod,
        school: JuristicSchool,
        no_cache: bool,
    ) -> Result<FetchedSchedule, PrayError> {
        let key = prayer_cache_key(coords, date, method, school);
        let now = self.clock.unix_secs();

        let stale = if no_cache {
            None
        } else {
            match self.cache.get::<PrayerSchedule>(&key, now) {
                CacheLookup::Fresh(schedule) => {
                    return Ok(FetchedSchedule {
                        schedule,
                        is_stale: false,
                    });
                }
                CacheLookup::Stale(schedule) => Some(schedule),
                CacheLookup::Miss => None,
            }
        };

        match self.provider.fetch_schedule(coords, date, method, school) {
            Ok(schedule) => {
                let _ = self.cache.put(&key, &schedule, PRAYER_TTL_SECS, now);
                Ok(FetchedSchedule {
                    schedule,
                    is_stale: false,
                })
            }
            Err(err) => {
                if let Some(cached) = stale.filter(|_| err.allows_stale_fallback()) {
                    Ok(FetchedSchedule {
                        schedule: cached,
                        is_stale: true,
                    })
                } else {
                    Err(err)
                }
            }
        }
    }
}

/// Top-level application runner wired with explicit I/O seams.
#[allow(clippy::too_many_arguments)]
pub fn run<H, C, K, R, W, E>(
    cli: &Cli,
    env: &EnvConfig,
    config_path: &Path,
    http: &H,
    cache: &C,
    clock: &K,
    is_tty: bool,
    stdin: &mut R,
    stdout: &mut W,
    stderr: &mut E,
) -> Result<(), PrayError>
where
    H: HttpClient,
    C: CacheStore,
    K: Clock,
    R: BufRead,
    W: Write,
    E: Write,
{
    match &cli.command {
        Some(Commands::Init) => run_init(config_path, stdin, stdout),
        Some(Commands::Config { action }) => {
            run_config(action, &cli.prayer, env, config_path, stdout, stderr)
        }
        Some(Commands::Cache { action }) => run_cache(action, cache, stdout),
        None => run_prayer(
            &cli.prayer,
            env,
            config_path,
            http,
            cache,
            clock,
            is_tty,
            stdout,
            stderr,
        ),
    }
}

/// Executes the default daily prayer-times command.
#[allow(clippy::too_many_arguments)]
pub fn run_prayer<H, C, K, W, E>(
    args: &PrayerArgs,
    env: &EnvConfig,
    config_path: &Path,
    http: &H,
    cache: &C,
    clock: &K,
    is_tty: bool,
    stdout: &mut W,
    stderr: &mut E,
) -> Result<(), PrayError>
where
    H: HttpClient,
    C: CacheStore,
    K: Clock,
    W: Write,
    E: Write,
{
    let explicit_date = args.validate_date()?;
    let (file_cfg, perm_warning) = load_config_file(config_path)?;
    if !args.oneline {
        if let Some(warning) = perm_warning {
            let _ = writeln!(stderr, "{warning}");
        }
    }

    let resolved = merge_configs(args, env, &file_cfg)?;
    let api_key = resolved.api_key.ok_or_else(missing_api_key_error)?;

    let geocoder = OpenMeteoGeocoder::new(http);
    let ip_locator = IpWhoIsLocator::new(http);
    let resolver = LocationResolver::new(&geocoder, &ip_locator, cache, clock);
    let loc_result = resolver.resolve(&resolved.location, args.no_cache)?;

    let base_today = loc_result
        .location
        .timezone
        .as_deref()
        .and_then(|tz| tz.parse::<chrono_tz::Tz>().ok())
        .map(|tz| local_today(clock.now(), tz))
        .unwrap_or_else(|| DateTime::<chrono::Utc>::from(clock.now()).date_naive());

    let requested_date = if let Some(date) = explicit_date {
        date
    } else if args.tomorrow {
        base_today
            .succ_opt()
            .ok_or_else(|| PrayError::Validation("cannot compute tomorrow's date".to_string()))?
    } else {
        base_today
    };

    let api_client = IslamicApiClient::new(http, api_key);
    let prayer_service = PrayerService::new(&api_client, cache, clock);
    let fetched = prayer_service.get_schedule(
        loc_result.location.coords,
        requested_date,
        resolved.method,
        resolved.school,
        args.no_cache,
    )?;

    let mut is_stale = loc_result.is_stale || fetched.is_stale;
    let tz_opt = resolve_timezone(
        &fetched.schedule.timezone,
        loc_result.location.timezone.as_deref(),
    );

    let next_prayer = match tz_opt {
        Some(tz) => {
            let tomorrow_fajr = if is_after_isha(&fetched.schedule, requested_date, clock.now(), tz)
            {
                match requested_date.succ_opt() {
                    Some(next_date) => match prayer_service.get_schedule(
                        loc_result.location.coords,
                        next_date,
                        resolved.method,
                        resolved.school,
                        args.no_cache,
                    ) {
                        Ok(next_sched) => {
                            if next_sched.is_stale {
                                is_stale = true;
                            }
                            Some(next_sched.schedule.times.fajr)
                        }
                        Err(_) => None,
                    },
                    None => None,
                }
            } else {
                None
            };

            compute_next_prayer(
                &fetched.schedule,
                tomorrow_fajr.as_deref(),
                requested_date,
                clock.now(),
                tz,
            )
        }
        None => None,
    };

    let view = ScheduleView {
        location_label: loc_result.location.label,
        schedule: fetched.schedule,
        next_prayer,
        is_stale,
    };

    let render_opts = RenderOptions {
        use_color: resolve_use_color(
            resolved.color,
            env.no_color.as_deref(),
            env.clicolor_force.as_deref(),
            is_tty,
        ),
        icon_mode: resolve_icon_mode(resolved.icons, is_tty),
        time_format: resolved.time_format,
        show_all: args.all,
    };

    if args.oneline {
        let Some(next) = view.next_prayer.as_ref() else {
            return Err(PrayError::Network(
                "next prayer time unavailable".to_string(),
            ));
        };
        render_oneline(stdout, next, &render_opts)
    } else {
        render_schedule(stdout, &view, &render_opts)
    }
}

/// Runs the `pray config` subcommand.
pub fn run_config<W: Write, E: Write>(
    action: &ConfigAction,
    args: &PrayerArgs,
    env: &EnvConfig,
    config_path: &Path,
    stdout: &mut W,
    stderr: &mut E,
) -> Result<(), PrayError> {
    match action {
        ConfigAction::Path => {
            writeln!(stdout, "{}", config_path.display())?;
            Ok(())
        }
        ConfigAction::Show { reveal } => {
            let (file_cfg, perm_warning) = load_config_file(config_path)?;
            if let Some(warning) = perm_warning {
                let _ = writeln!(stderr, "{warning}");
            }
            let resolved = merge_configs(args, env, &file_cfg)?;
            let text = format_resolved_config(&resolved, *reveal);
            write!(stdout, "{text}")?;
            Ok(())
        }
        ConfigAction::Set { key, value } => {
            let (mut file_cfg, _) = load_config_file(config_path)?;
            set_config_key(&mut file_cfg, key, value)?;
            save_config_file(config_path, &file_cfg)?;
            writeln!(stdout, "Updated `{key}` in {}", config_path.display())?;
            Ok(())
        }
        ConfigAction::Unset { key } => {
            let (mut file_cfg, _) = load_config_file(config_path)?;
            unset_config_key(&mut file_cfg, key)?;
            save_config_file(config_path, &file_cfg)?;
            writeln!(stdout, "Unset `{key}` in {}", config_path.display())?;
            Ok(())
        }
    }
}

/// Runs the `pray cache` subcommand.
pub fn run_cache<C: CacheStore, W: Write>(
    action: &CacheAction,
    cache: &C,
    stdout: &mut W,
) -> Result<(), PrayError> {
    match action {
        CacheAction::Status => {
            let status = cache.status()?;
            let total_entries: usize = status.entries_by_namespace.values().sum();
            writeln!(stdout, "Cache directory : {}", status.path.display())?;
            writeln!(stdout, "Total entries   : {total_entries}")?;
            writeln!(
                stdout,
                "Total size      : {}",
                format_bytes(status.total_bytes)
            )?;
            if !status.entries_by_namespace.is_empty() {
                for (ns, count) in &status.entries_by_namespace {
                    writeln!(stdout, "  {ns:<14}: {count}")?;
                }
            }
            Ok(())
        }
        CacheAction::Clear => {
            let removed = cache.clear()?;
            writeln!(stdout, "Cleared {removed} cached file(s).")?;
            Ok(())
        }
    }
}

/// Runs the interactive `pray init` setup wizard.
pub fn run_init<R: BufRead, W: Write>(
    config_path: &Path,
    stdin: &mut R,
    stdout: &mut W,
) -> Result<(), PrayError> {
    if config_path.exists() {
        let answer = prompt(
            stdin,
            stdout,
            &format!(
                "`{}` already exists. Overwrite? [y/N]: ",
                config_path.display()
            ),
        )?;
        if !matches!(answer.to_ascii_lowercase().as_str(), "y" | "yes") {
            writeln!(stdout, "Aborted.")?;
            return Ok(());
        }
    }

    writeln!(stdout, "pray setup wizard")?;
    writeln!(
        stdout,
        "Get a free IslamicAPI key at: {API_KEY_DASHBOARD_URL}"
    )?;
    writeln!(stdout)?;

    let api_key = loop {
        let input = prompt(stdin, stdout, "IslamicAPI key: ")?;
        if !input.is_empty() {
            break input;
        }
        writeln!(stdout, "API key cannot be empty.")?;
    };

    let mut cfg = ConfigFile::default();
    set_config_key(&mut cfg, "api.key", &api_key)?;

    writeln!(stdout, "\nDefault location strategy:")?;
    writeln!(stdout, "  1) Auto-detect via IP (default)")?;
    writeln!(stdout, "  2) City and country")?;
    writeln!(stdout, "  3) Explicit latitude and longitude")?;
    let loc_choice = prompt(stdin, stdout, "Choice [1]: ")?;

    match loc_choice.as_str() {
        "2" => {
            let city = prompt(stdin, stdout, "City: ")?;
            let country = prompt(stdin, stdout, "Country: ")?;
            set_config_key(&mut cfg, "location.city", &city)?;
            set_config_key(&mut cfg, "location.country", &country)?;
        }
        "3" => {
            let lat = prompt(stdin, stdout, "Latitude (-90..=90): ")?;
            let lon = prompt(stdin, stdout, "Longitude (-180..=180): ")?;
            let label = prompt(stdin, stdout, "Label (optional): ")?;
            set_config_key(&mut cfg, "location.lat", &lat)?;
            set_config_key(&mut cfg, "location.lon", &lon)?;
            if !label.is_empty() {
                set_config_key(&mut cfg, "location.label", &label)?;
            }
        }
        _ => {}
    }

    let method = prompt(stdin, stdout, "Calculation method [mwl]: ")?;
    let method_val = if method.is_empty() { "mwl" } else { &method };
    let _: CalculationMethod = method_val.parse()?;
    set_config_key(&mut cfg, "defaults.method", method_val)?;

    let school = prompt(stdin, stdout, "Juristic school (shafi/hanafi) [shafi]: ")?;
    let school_val = if school.is_empty() { "shafi" } else { &school };
    let _: JuristicSchool = school_val.parse()?;
    set_config_key(&mut cfg, "defaults.school", school_val)?;

    let fmt = prompt(stdin, stdout, "Time format (24h/12h) [24h]: ")?;
    let fmt_val = if fmt.is_empty() { "24h" } else { &fmt };
    let _: TimeFormat = fmt_val.parse()?;
    set_config_key(&mut cfg, "defaults.time_format", fmt_val)?;

    let icons = prompt(
        stdin,
        stdout,
        "Icon style (auto/nerd/emoji/ascii/none) [auto]: ",
    )?;
    let icons_val = if icons.is_empty() { "auto" } else { &icons };
    let _: IconMode = icons_val.parse()?;
    set_config_key(&mut cfg, "defaults.icons", icons_val)?;

    save_config_file(config_path, &cfg)?;
    writeln!(stdout, "\nSaved configuration to {}", config_path.display())?;
    Ok(())
}

fn prompt<R: BufRead, W: Write>(
    stdin: &mut R,
    stdout: &mut W,
    message: &str,
) -> Result<String, PrayError> {
    write!(stdout, "{message}")?;
    stdout.flush()?;
    let mut line = String::new();
    stdin.read_line(&mut line)?;
    Ok(line.trim().to_string())
}

fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KiB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MiB", bytes as f64 / (1024.0 * 1024.0))
    }
}
