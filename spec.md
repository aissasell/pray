# `pray` — Product & Functional Specification

> **Status:** Updated for offline-first architecture
> **Edition / Target:** Rust 2021 binary crate (`pray`)
> **External Services (optional):** `ipwho.is` (IP geolocation) · Open-Meteo (geocoding & timezone lookup) · AlAdhan (`gToHCalendar` monthly Hijri calendar)
> **Related docs:** [architecture.md](architecture.md) · [README.md](README.md)

---

## 1. Overview & Goals

`pray` is a fast, offline-first Rust command-line tool that calculates daily Islamic prayer times locally using astronomical solar equations — requiring **zero API keys** — and displays them cleanly in your terminal with optional colors and Nerd Font icons.

### Core Principles

1. **Offline-first calculation:** All 5 obligatory prayers, `Sunrise`, auxiliary times, prohibited windows, and Hijri dates are computed locally in pure Rust (`src/calc/`). With coordinates + timezone configured, `pray` makes zero HTTP calls.
2. **Instant startup:** Synchronous HTTP (`ureq` + `rustls`), no async runtime overhead, and local XDG caching keep invocations instantaneous.
3. **Flexible location & timezone discovery:** Works out of the box via `ipwho.is` IP auto-detection, supports `--city`/`--country` via Open-Meteo geocoding, and supports explicit `--lat`/`--lon` with Open-Meteo timezone lookup (falling back to host system timezone or UTC when offline).
4. **Graceful terminal UX:** Rich colors and Nerd Font icons in interactive terminals, with clean fallbacks to `emoji`, `ascii`, `none`, and plain text when piped or when `NO_COLOR` is set.
5. **Backward-compatible config:** Legacy `[api]` tables in existing `config.toml` files are silently ignored.

---

## 2. CLI Interface Specification

### 2.1 Command Synopsis

```text
pray [OPTIONS] [COMMAND]

Commands:
  init                  Interactive first-run setup wizard (writes config.toml)
  config <SUBCOMMAND>   Inspect or update configuration
    show                  Print effective merged configuration
    path                  Print the resolved path to config.toml
    set <KEY> <VALUE>     Set a configuration key in config.toml
    unset <KEY>           Remove a configuration key from config.toml
  cache <SUBCOMMAND>    Inspect or manage the local disk cache
    status                Show cache directory, entry count, and total size
    clear                 Delete all cached files
  help [COMMAND]        Print help information
```

### 2.2 Options & Flags (Root Command)

| Short | Long | Value | Default | Env Var | Mutually Exclusive With | Description |
|---|---|---|---|---|---|---|
| `-c` | `--city` | `<CITY>` | — | — | `--lat`, `--lon`, `--auto` | City name to geocode (requires `--country`). |
| `-C` | `--country` | `<COUNTRY>` | — | — | `--lat`, `--lon`, `--auto` | Country name or ISO code to geocode (requires `--city`). |
| — | `--lat` | `<LAT>` | — | — | `--city`, `--country`, `--auto` | Latitude in decimal degrees (`-90.0..=90.0`; requires `--lon`). |
| — | `--lon` | `<LON>` | — | — | `--city`, `--country`, `--auto` | Longitude in decimal degrees (`-180.0..=180.0`; requires `--lat`). |
| — | `--tz` | `<IANA>` | auto | `PRAY_TZ` | — | IANA timezone override (e.g., `America/Chicago`). |
| — | `--auto` | flag | `false` | — | `--lat`, `--lon`, `--city`, `--country` | Force automatic IP geolocation, overriding saved `[location]`. |
| `-d` | `--date` | `<YYYY-MM-DD>` | today (loc tz) | — | `--tomorrow`, `--oneline` | Show prayer times for a specific Gregorian date. |
| `-t` | `--tomorrow` | flag | `false` | — | `--date`, `--oneline` | Show prayer times for tomorrow (in the location's timezone). |
| `-m` | `--method` | `<METHOD>` | `mwl` | `PRAY_METHOD` | — | Calculation method slug or numeric ID (`0-5`, `7-23`). |
| `-s` | `--school` | `<SCHOOL>` | `shafi` | `PRAY_SCHOOL` | — | Juristic school for Asr: `shafi` (`standard`) or `hanafi`. |
| — | `--high-lat` | `<RULE>` | `angle-based` | `PRAY_HIGH_LAT` | — | High-latitude rule: `angle-based`, `middle-of-night`, `one-seventh`, `none`. |
| — | `--hijri-source` | `<SOURCE>` | `aladhan` | `PRAY_HIJRI_SOURCE` | — | Hijri calendar source: `aladhan` (30d cache, offline fallback) or `local`. |
| — | `--hijri-shift` | `<DAYS>` | `0` | `PRAY_HIJRI_SHIFT` | — | Use local Hijri date shifted by `-2..=+2` days (CLI overrides AlAdhan; config acts as offline backup). |
| `-a` | `--all` | flag | `false` | — | `--oneline` | Include auxiliary times and prohibited prayer times. |
| — | `--oneline` | flag | `false` | — | `--all`, `--tomorrow`, `--date` | Print a single compact line for shell prompts and status bars. |
| — | `--12h` | flag | `false` | `PRAY_TIME_FORMAT=12h` | `--24h` | Format times using 12-hour clock with AM/PM. |
| — | `--24h` | flag | `true` | `PRAY_TIME_FORMAT=24h` | `--12h` | Format times using 24-hour clock. |
| — | `--icons` | `<MODE>` | `auto` | `PRAY_ICONS` | — | Icon set: `auto`, `nerd`, `emoji`, `ascii`, `none`. |
| — | `--color` | `<WHEN>` | `auto` | `NO_COLOR`, `CLICOLOR_FORCE` | — | Color output: `auto`, `always`, `never`. |
| — | `--no-cache` | flag | `false` | — | — | Bypass cache reads and refresh cached location/timezone entries on success. |
| `-h` | `--help` | flag | — | — | — | Print help summary and exit. |
| `-V` | `--version` | flag | — | — | — | Print version and exit. |

Every prompt flag has exactly one canonical name (zero `clap` aliases).

### 2.3 Validation Rules

All CLI validation failures exit with status code `2`:

- `--lat` and `--lon` must be paired, finite, and within `-90.0..=90.0` / `-180.0..=180.0`.
- `--city` and `--country` must be paired and non-empty after trimming.
- `--tz` must be a valid IANA timezone identifier recognized by `chrono-tz`.
- `--date` must be strictly zero-padded `YYYY-MM-DD`.
- `--method` must match one of the 23 supported slugs or numeric IDs (`0-5`, `7-23`). Unknown IDs fail validation.
- `--school` must be `shafi`, `standard` (normalized to `shafi`), or `hanafi`.
- `--high-lat` must be `angle-based`, `middle-of-night`, `one-seventh`, or `none`.
- `--hijri-shift` must be an integer in `-2..=+2` (negative values parse cleanly without `--`).
- `[tune]` offsets must be integers in `-60..=60` minutes.

---

## 3. Configuration (`config.toml`)

Path: `$XDG_CONFIG_HOME/pray/config.toml` (fallback: `~/.config/pray/config.toml`).
Precedence: **CLI flags > environment variables > `config.toml` > defaults**.

```toml
[location]
# Option A: fixed coordinates (100% offline when timezone is also set)
# lat = 33.9652
# lon = -86.0322
# label = "Gadsden, Alabama"
# timezone = "America/Chicago"

# Option B: city and country (geocoded via Open-Meteo, cached 30 days)
# city = "London"
# country = "United Kingdom"

[defaults]
method = "mwl"
school = "shafi"
high_lat = "angle-based"
hijri_shift = 0
time_format = "24h"
icons = "auto"
color = "auto"

[tune]
# Optional per-prayer minute offsets (-60..=60)
# fajr = 0
# sunrise = 0
# dhuhr = 0
# asr = 0
# maghrib = 0
# isha = 0
```

Valid `pray config set` / `unset` keys:
- `location.{lat,lon,label,city,country,timezone}`
- `defaults.{method,school,high_lat,hijri_source,hijri_shift,time_format,icons,color}`
- `tune.{fajr,sunrise,dhuhr,asr,maghrib,isha}`

`pray config set` accepts negative values directly (e.g., `pray config set tune.fajr -3`, `pray config set defaults.hijri_shift -1`). Legacy `[api]` tables in existing config files are silently ignored.

---

## 4. Location & Timezone Resolution

### 4.1 Location Pipeline (5-Step Precedence)

1. CLI `--lat` / `--lon`
2. CLI `--city` / `--country` → Open-Meteo Geocoding (`geo/` cache, 30d TTL)
3. CLI `--auto` → `ipwho.is` (`ip/` cache, 30m TTL)
4. `config.toml` `[location]` (coordinates take precedence over city/country; partial pairs fail with exit code `3`)
5. Fallback → `ipwho.is` (`ip/` cache, 30m TTL)

US locations omit `United States` and display the state instead (e.g., `Gadsden, Alabama`).

### 4.2 Timezone Resolution Pipeline

1. Explicit override: `--tz` > `PRAY_TZ` > `location.timezone`
2. Location metadata from `OpenMeteoGeocoder` or `IpWhoIsLocator`
3. Cached Open-Meteo lookup (`tz/{lat_4dp}_{lon_4dp}.json`, 30d TTL)
4. Live Open-Meteo lookup (`https://api.open-meteo.com/v1/forecast?latitude=...&longitude=...&timezone=auto&forecast_days=1`)
5. Stale `tz/` cache entry if offline (prints offline footer in full view)
6. Host system IANA timezone via `iana-time-zone` (emits warning on `stderr`, suppressed in `--oneline`)
7. `UTC` fallback (emits warning on `stderr`, suppressed in `--oneline`)

---

## 5. Offline Calculation Engine

- **Solar ephemeris:** Low-precision USNO/Meeus Julian Day, apparent declination, and equation of time.
- **Transit:** Computed in UTC relative to `local_noon` in the target `chrono_tz::Tz` with wrapped longitude delta (`[-12, 12)`) for DST and International Date Line safety.
- **Sunrise / Sunset:** Solar altitude `-0.8333°` (refraction + solar semi-diameter), refined in 2 passes.
- **Asr:** Shadow length factor `1.0` (`Shafi`/`standard`) or `2.0` (`Hanafi`).
- **23 Calculation Methods:** `jafari` (0), `karachi` (1), `isna` (2), `mwl` (3), `makkah` (4, `+120m` in Ramadan / `+90m` otherwise), `egypt` (5), `tehran` (7), `gulf` (8), `kuwait` (9), `qatar` (10), `singapore` (11), `france` (12), `turkey` (13), `russia` (14), `moonsighting` (15), `dubai` (16), `jakim` (17), `tunisia` (18), `algeria` (19), `kemenag` (20), `morocco` (21), `portugal` (22), `jordan` (23).
- **High-latitude rule:** Applied above `48°` latitude (or when twilight cannot be solved) using `angle-based`, `middle-of-night`, `one-seventh`, or `none`.
- **Derived times:** `Imsak` (`fajr - 10m`), `Sunset`, `Midnight`, `First Third`, `Last Third` (using sunset → next sunrise, or next Fajr for Jafari/Tehran).
- **Prohibited windows:** `Sunrise` (`[sunrise, sunrise + 15m]`), `Zawal` (`[dhuhr - 10m, dhuhr]`), `Sunset` (`[sunset - 15m, sunset]`).
- **Hijri calendar:** Defaults to AlAdhan's monthly `GET /v1/gToHCalendar/{month}/{year}` endpoint (cached 30 days under `hijri/{YYYY-MM}.json`, no coordinates sent). Falls back automatically to stale cache or local tabular/Kuwaiti conversion (epoch `1948439`) + `defaults.hijri_shift`. Passing `--hijri-shift` explicitly on the CLI forces local calculation for that run; `--hijri-source local` disables AlAdhan requests; `--oneline` never performs live AlAdhan calls.

---

## 6. Caching & Exit Codes

### 6.1 Cache Namespaces (`$XDG_CACHE_HOME/pray/`)

| Namespace | Key Pattern | TTL |
|---|---|---|
| `hijri` | `hijri/{YYYY-MM}.json` | 30 days (`2592000s`) |
| `tz` | `tz/{lat_4dp}_{lon_4dp}.json` | 30 days (`2592000s`) |
| `geo` | `geo/{country_slug}_{city_slug}.json` | 30 days (`2592000s`) |
| `ip` | `ip/current.json` | 30 minutes (`1800s`) |

Expired entries remain on disk for automatic offline stale-cache fallback unless `--no-cache` is passed.

### 6.2 Exit Codes

| Code | Category |
|---|---|
| `0` | Success |
| `1` | Runtime, network, HTTP (`429`/`5xx`), parse, or I/O error |
| `2` | CLI usage or validation error |
| `3` | Configuration file error |
| `4` | Location resolution error |
