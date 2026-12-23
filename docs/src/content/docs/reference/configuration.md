---
title: Configuration (config.toml)
description: Configuration file schema, precedence rules, environment variables, supported keys, and secret-safety guarantees.
---

`pray` reads configuration from `$XDG_CONFIG_HOME/pray/config.toml` (falling back to `~/.config/pray/config.toml` via the `directories` crate). Print the exact path on your system with:

```sh
pray config path
```

## Precedence Order

From highest to lowest priority:

1. **CLI flags** (e.g., `--method isna`, `--school hanafi`)
2. **Environment variables**
3. **`config.toml`**
4. **Built-in defaults** (`method = "mwl"`, `school = "shafi"`, `time_format = "24h"`, `icons = "auto"`, `color = "auto"`)

## Environment Variables

| Variable | Values | Purpose |
| --- | --- | --- |
| `ISLAMICAPI_KEY` | string | IslamicAPI key (recommended over `--api-key`). |
| `PRAY_METHOD` | slug or integer ID | Default calculation method. |
| `PRAY_SCHOOL` | `shafi`, `standard`, `hanafi` | Default juristic school for Asr. |
| `PRAY_TIME_FORMAT` | `24h`, `12h` | Default clock format. |
| `PRAY_ICONS` | `auto`, `nerd`, `emoji`, `ascii`, `none` | Default icon mode. |
| `NO_COLOR` | any non-empty value | Disables color when `--color=auto`. |
| `CLICOLOR_FORCE` | non-empty and not `"0"` | Forces color when `--color=auto` and `NO_COLOR` is unset. |

## `config.toml` Schema

Every key is optional (except an API key must come from `api.key`, `ISLAMICAPI_KEY`, or `--api-key`).

```toml
[api]
key = "your_islamicapi_key"

[location]
# Option A: fixed coordinates (takes precedence over city/country if both are set)
# lat = 51.5074
# lon = -0.1278
# label = "London, United Kingdom"

# Option B: city and country (geocoded via Open-Meteo and cached for 30 days)
# city = "London"
# country = "United Kingdom"

# Leave [location] omitted to auto-detect via IP geolocation.

[defaults]
method = "mwl"          # Calculation method slug or numeric ID
school = "shafi"        # "shafi" (alias "standard") or "hanafi"
time_format = "24h"     # "24h" or "12h"
icons = "auto"          # "auto", "nerd", "emoji", "ascii", or "none"
color = "auto"          # "auto", "always", or "never"
```

## Valid `pray config set` / `unset` Keys

| Key | Type / Values | Notes |
| --- | --- | --- |
| `api.key` | non-empty string | Masked in `pray config show` unless `--reveal` is passed. |
| `location.lat` | float (`-90.0..=90.0`) | Must be paired with `location.lon`. |
| `location.lon` | float (`-180.0..=180.0`) | Must be paired with `location.lat`. |
| `location.label` | string | Optional display name for fixed coordinates. |
| `location.city` | non-empty string | Must be paired with `location.country`. |
| `location.country` | non-empty string | Must be paired with `location.city`. |
| `defaults.method` | method slug or numeric ID | Normalized to canonical slug (or number). |
| `defaults.school` | `shafi`, `standard`, `hanafi` | `standard` normalizes to `shafi`. |
| `defaults.time_format` | `24h`, `12h` | |
| `defaults.icons` | `auto`, `nerd`, `emoji`, `ascii`, `none` | |
| `defaults.color` | `auto`, `always`, `never` | |

Unknown keys or invalid values exit with status code `2`.

```sh
pray config set defaults.school hanafi
pray config set location.city "London"
pray config set location.country "UK"
pray config show              # api.key masked as ****1234
pray config show --reveal     # prints full api.key
pray config unset location.city
```

## Security & Redaction

- `pray init`, `pray config set`, and `pray config unset` write `config.toml` atomically with `0600` permissions on Unix.
- If an existing `config.toml` has group or world permission bits set, `pray` prints a warning to `stderr` suggesting `chmod 600` (suppressed in `--oneline` mode).
- Raw API keys are wrapped in a redacted `SecretString` type and scrubbed from HTTP/transport errors (`api_key=REDACTED`). API keys are never written into cache file names or payloads.
