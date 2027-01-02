---
title: Configuration (config.toml)
description: Configuration file schema, precedence rules, environment variables, per-prayer tuning, and supported keys.
---

`pray` reads configuration from `$XDG_CONFIG_HOME/pray/config.toml` (falling back to `~/.config/pray/config.toml` via the `directories` crate). Print the exact path on your system with:

```sh
pray config path
```

## Precedence Order

From highest to lowest priority:

1. **CLI flags** (e.g., `--method isna`, `--school hanafi`, `--tz America/Chicago`)
2. **Environment variables**
3. **`config.toml`**
4. **Built-in defaults** (`method = "mwl"`, `school = "shafi"`, `high_lat = "angle-based"`, `hijri_source = "aladhan"`, `hijri_shift = 0`, `time_format = "24h"`, `icons = "auto"`, `color = "auto"`)

## Environment Variables

| Variable | Values | Purpose |
| --- | --- | --- |
| `PRAY_TZ` | IANA identifier | Default timezone override (e.g., `America/Chicago`). |
| `PRAY_METHOD` | slug or numeric ID (`0-5`, `7-23`) | Default calculation method. |
| `PRAY_SCHOOL` | `shafi`, `standard`, `hanafi` | Default juristic school for Asr. |
| `PRAY_HIGH_LAT` | `angle-based`, `middle-of-night`, `one-seventh`, `none` | Default high-latitude adjustment rule. |
| `PRAY_HIJRI_SOURCE` | `aladhan`, `local` | Default Hijri calendar source (`aladhan` with offline fallback, or `local`). |
| `PRAY_HIJRI_SHIFT` | integer (`-2..=+2`) | Offline/local Hijri date day shift fallback. |
| `PRAY_TIME_FORMAT` | `24h`, `12h` | Default clock format. |
| `PRAY_ICONS` | `auto`, `nerd`, `emoji`, `ascii`, `none` | Default icon mode. |
| `NO_COLOR` | any non-empty value | Disables color when `--color=auto`. |
| `CLICOLOR_FORCE` | non-empty and not `"0"` | Forces color when `--color=auto` and `NO_COLOR` is unset. |

## `config.toml` Schema

Every key is optional. Legacy `[api]` sections from older versions are silently ignored.

```toml
[location]
# Option A: fixed coordinates (100% offline when timezone is also set)
# lat = 33.9652
# lon = -86.0322
# label = "Gadsden, Alabama"
# timezone = "America/Chicago"

# Option B: city and country (geocoded via Open-Meteo and cached for 30 days)
# city = "London"
# country = "United Kingdom"

# Leave [location] omitted to auto-detect via ipwho.is.

[defaults]
method = "mwl"           # Calculation method slug or numeric ID (0-5, 7-23)
school = "shafi"         # "shafi" ("standard") or "hanafi"
high_lat = "angle-based" # "angle-based", "middle-of-night", "one-seventh", or "none"
hijri_source = "aladhan" # "aladhan" (30-day monthly cache) or "local" (zero HTTP)
hijri_shift = 0          # Offline/local day shift fallback in -2..=+2
time_format = "24h"      # "24h" or "12h"
icons = "auto"           # "auto", "nerd", "emoji", "ascii", or "none"
color = "auto"           # "auto", "always", or "never"

# Optional per-prayer minute offsets (-60..=60)
# [tune]
# fajr = -2
# sunrise = 0
# dhuhr = 1
# asr = 0
# maghrib = 0
# isha = 0
```

## Valid `pray config set` / `unset` Keys

| Key | Type / Values | Notes |
| --- | --- | --- |
| `location.lat` | float (`-90.0..=90.0`) | Must be paired with `location.lon`. |
| `location.lon` | float (`-180.0..=180.0`) | Must be paired with `location.lat`. |
| `location.label` | string | Optional display name for fixed coordinates. |
| `location.city` | non-empty string | Must be paired with `location.country`. |
| `location.country` | non-empty string | Must be paired with `location.city`. |
| `location.timezone` | IANA timezone string | Overrides Open-Meteo lookup (e.g., `America/Chicago`). |
| `defaults.method` | method slug or numeric ID (`0-5`, `7-23`) | Normalized to canonical slug; see [Calculation Methods](/pray/reference/methods/). |
| `defaults.school` | `shafi`, `standard`, `hanafi` | `standard` normalizes to `shafi`. |
| `defaults.high_lat` | `angle-based`, `middle-of-night`, `one-seventh`, `none` | |
| `defaults.hijri_source` | `aladhan`, `local` | Defaults to `aladhan` (30-day cache, automatic offline fallback). |
| `defaults.hijri_shift` | integer (`-2..=+2`) | Offline/local Hijri day shift fallback. |
| `defaults.time_format` | `24h`, `12h` | |
| `defaults.icons` | `auto`, `nerd`, `emoji`, `ascii`, `none` | |
| `defaults.color` | `auto`, `always`, `never` | |
| `tune.fajr` | integer (`-60..=60`) | Minute offset added to Fajr. |
| `tune.sunrise` | integer (`-60..=60`) | Minute offset added to Sunrise. |
| `tune.dhuhr` | integer (`-60..=60`) | Minute offset added to Dhuhr. |
| `tune.asr` | integer (`-60..=60`) | Minute offset added to Asr. |
| `tune.maghrib` | integer (`-60..=60`) | Minute offset added to Maghrib. |
| `tune.isha` | integer (`-60..=60`) | Minute offset added to Isha. |

Unknown keys or invalid values exit with status code `2`. Negative values work directly without `--`:

```sh
pray config set location.timezone America/Chicago
pray config set defaults.school hanafi
pray config set defaults.high_lat one-seventh
pray config set defaults.hijri_source local
pray config set defaults.hijri_shift -1
pray config set tune.fajr -2
pray config show
pray config unset location.city
```

`pray init`, `pray config set`, and `pray config unset` write `config.toml` atomically with `0600` permissions on Unix.
