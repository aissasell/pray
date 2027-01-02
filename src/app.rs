use std::io::{BufRead, Write};
use std::path::Path;

use crate::cache::CacheStore;
use crate::calc::{calculate_schedule_with_hijri, CalcOptions};
use crate::cli::{CacheAction, Cli, Commands, ConfigAction, PrayerArgs};
use crate::clock::Clock;
use crate::config::{
    format_resolved_config, load_config_file, merge_configs, save_config_file, set_config_key,
    unset_config_key, ConfigFile, ConfigSource, EnvConfig,
};
use crate::domain::options::{
    CalculationMethod, HijriSource, IconMode, JuristicSchool, TimeFormat,
};
use crate::domain::schedule::{compute_next_prayer, is_after_isha, local_today, ScheduleView};
use crate::error::PrayError;
use crate::hijri::{AladhanHijriLookup, HijriResolver};
use crate::http::HttpClient;
use crate::location::geocoder::OpenMeteoGeocoder;
use crate::location::ip::IpWhoIsLocator;
use crate::location::timezone::{OpenMeteoTimezoneLookup, SystemTimezone, TimezoneResolver};
use crate::location::LocationResolver;
use crate::render::icons::resolve_icon_mode;
use crate::render::theme::resolve_use_color;
use crate::render::{render_oneline, render_schedule, RenderOptions};

/// Top-level application runner wired with explicit I/O seams.
#[allow(clippy::too_many_arguments)]
pub fn run<H, C, K, S, R, W, E>(
    cli: &Cli,
    env: &EnvConfig,
    config_path: &Path,
    http: &H,
    cache: &C,
    clock: &K,
    sys_tz: &S,
    is_tty: bool,
    stdin: &mut R,
    stdout: &mut W,
    stderr: &mut E,
) -> Result<(), PrayError>
where
    H: HttpClient,
    C: CacheStore,
    K: Clock,
    S: SystemTimezone,
    R: BufRead,
    W: Write,
    E: Write,
{
    match &cli.command {
        Some(Commands::Init) => run_init(config_path, stdin, stdout),
        Some(Commands::Config { action }) => {
            run_config(action, &cli.prayer, env, config_path, stdout)
        }
        Some(Commands::Cache { action }) => run_cache(action, cache, stdout),
        None => run_prayer(
            &cli.prayer,
            env,
            config_path,
            http,
            cache,
            clock,
            sys_tz,
            is_tty,
            stdout,
            stderr,
        ),
    }
}

/// Executes the default daily prayer-times command.
#[allow(clippy::too_many_arguments)]
pub fn run_prayer<H, C, K, S, W, E>(
    args: &PrayerArgs,
    env: &EnvConfig,
    config_path: &Path,
    http: &H,
    cache: &C,
    clock: &K,
    sys_tz: &S,
    is_tty: bool,
    stdout: &mut W,
    stderr: &mut E,
) -> Result<(), PrayError>
where
    H: HttpClient,
    C: CacheStore,
    K: Clock,
    S: SystemTimezone,
    W: Write,
    E: Write,
{
    let explicit_date = args.validate_date()?;
    let file_cfg = load_config_file(config_path)?;
    let resolved = merge_configs(args, env, &file_cfg)?;

    let geocoder = OpenMeteoGeocoder::new(http);
    let ip_locator = IpWhoIsLocator::new(http);
    let loc_resolver = LocationResolver::new(&geocoder, &ip_locator, cache, clock);
    let loc_result = loc_resolver.resolve(&resolved.location, args.no_cache)?;

    let tz_lookup = OpenMeteoTimezoneLookup::new(http);
    let tz_resolver = TimezoneResolver::new(&tz_lookup, sys_tz, cache, clock);
    let tz_result = tz_resolver.resolve(resolved.timezone, &loc_result.location, args.no_cache);
    if !args.oneline {
        if let Some(warning) = tz_result.warning.as_deref() {
            let _ = writeln!(stderr, "{warning}");
        }
    }

    let tz = tz_result.tz;
    let base_today = local_today(clock.now(), tz);
    let requested_date = if let Some(date) = explicit_date {
        date
    } else if args.tomorrow {
        base_today
            .succ_opt()
            .ok_or_else(|| PrayError::Validation("cannot compute tomorrow's date".to_string()))?
    } else {
        base_today
    };

    let calc_opts = CalcOptions {
        method: resolved.method,
        school: resolved.school,
        high_lat: resolved.high_lat,
        hijri_shift: resolved.hijri_shift,
        tune: resolved.tune,
    };

    let hijri_lookup = AladhanHijriLookup::new(http);
    let hijri_resolver = HijriResolver::new(&hijri_lookup, cache, clock);
    let cli_shift_override = resolved.hijri_shift_source == ConfigSource::Cli;
    let hijri_result = hijri_resolver.resolve(
        requested_date,
        resolved.hijri_source,
        cli_shift_override,
        resolved.hijri_shift,
        args.no_cache,
        !args.oneline,
    );

    let schedule = calculate_schedule_with_hijri(
        loc_result.location.coords,
        requested_date,
        tz,
        &calc_opts,
        Some(hijri_result.date),
    );

    let tomorrow_fajr = if is_after_isha(&schedule, requested_date, clock.now(), tz) {
        requested_date.succ_opt().map(|next_date| {
            let next_hijri = hijri_resolver.resolve(
                next_date,
                resolved.hijri_source,
                cli_shift_override,
                resolved.hijri_shift,
                args.no_cache,
                false,
            );
            calculate_schedule_with_hijri(
                loc_result.location.coords,
                next_date,
                tz,
                &calc_opts,
                Some(next_hijri.date),
            )
            .times
            .fajr
        })
    } else {
        None
    };

    let next_prayer = compute_next_prayer(
        &schedule,
        tomorrow_fajr.as_deref(),
        requested_date,
        clock.now(),
        tz,
    );

    let view = ScheduleView {
        location_label: loc_result.location.label,
        schedule,
        next_prayer,
        is_stale: loc_result.is_stale || tz_result.is_stale || hijri_result.is_stale,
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
pub fn run_config<W: Write>(
    action: &ConfigAction,
    args: &PrayerArgs,
    env: &EnvConfig,
    config_path: &Path,
    stdout: &mut W,
) -> Result<(), PrayError> {
    match action {
        ConfigAction::Path => {
            writeln!(stdout, "{}", config_path.display())?;
            Ok(())
        }
        ConfigAction::Show => {
            let file_cfg = load_config_file(config_path)?;
            let resolved = merge_configs(args, env, &file_cfg)?;
            let text = format_resolved_config(&resolved);
            write!(stdout, "{text}")?;
            Ok(())
        }
        ConfigAction::Set { key, value } => {
            let mut file_cfg = load_config_file(config_path)?;
            set_config_key(&mut file_cfg, key, value)?;
            save_config_file(config_path, &file_cfg)?;
            writeln!(stdout, "Updated `{key}` in {}", config_path.display())?;
            Ok(())
        }
        ConfigAction::Unset { key } => {
            let mut file_cfg = load_config_file(config_path)?;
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

    writeln!(
        stdout,
        "pray setup wizard (offline-first — no API key required)"
    )?;
    writeln!(stdout)?;

    let mut cfg = ConfigFile::default();

    writeln!(stdout, "Default location strategy:")?;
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
            let timezone = prompt(
                stdin,
                stdout,
                "Timezone (optional IANA, e.g. America/Chicago): ",
            )?;
            set_config_key(&mut cfg, "location.lat", &lat)?;
            set_config_key(&mut cfg, "location.lon", &lon)?;
            if !label.is_empty() {
                set_config_key(&mut cfg, "location.label", &label)?;
            }
            if !timezone.is_empty() {
                set_config_key(&mut cfg, "location.timezone", &timezone)?;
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

    let hijri_src = prompt(
        stdin,
        stdout,
        "Hijri calendar source (aladhan/local) [aladhan]: ",
    )?;
    let hijri_src_val = if hijri_src.is_empty() {
        "aladhan"
    } else {
        &hijri_src
    };
    let _: HijriSource = hijri_src_val.parse()?;
    set_config_key(&mut cfg, "defaults.hijri_source", hijri_src_val)?;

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
