---
title: Usage & Locations
description: Learn how to view daily and extended prayer schedules, navigate dates, format times, and resolve locations and timezones offline.
---

## Daily Prayer Schedule

Running `pray` with no arguments calculates today's schedule locally and shows:

- Resolved location label
- Gregorian and Hijri dates
- Calculation method, juristic school, and IANA timezone
- The 5 obligatory prayers (`Fajr`, `Dhuhr`, `Asr`, `Maghrib`, `Isha`) plus `Sunrise` (dimmed and labeled `(non-obligatory)`)
- An inline highlight and timezone-aware countdown for the next obligatory prayer

```sh
pray
```

### Post-Isha Wrap-Around

When the current time in the location's timezone is at or after today's `Isha`, `pray` computes tomorrow's schedule locally (zero extra network requests) and displays the countdown to tomorrow's `Fajr`.

## Extended View (`--all` / `-a`)

Pass `--all` (or `-a`) to append two additional sections:

- **Auxiliary Times:** `Imsak`, `Sunset`, `Midnight`, `First Third`, and `Last Third`
- **Prohibited Times:** `Sunrise`, `Zawal`, and `Sunset` intervals

```sh
pray --all
```

## Time Format & Date Navigation

```sh
# 12-hour format with AM/PM (default is 24-hour)
pray --12h

# Force 24-hour format (overrides config.toml or PRAY_TIME_FORMAT=12h)
pray --24h

# Tomorrow's prayer times (in the resolved location's timezone)
pray --tomorrow

# Specific Gregorian date (strict YYYY-MM-DD)
pray --date 2026-03-01
```

`--date` and `--tomorrow` are mutually exclusive. When viewing any date other than today in the resolved location's timezone, no next-prayer highlight or countdown is displayed.

## Location Resolution Precedence

`pray` resolves your location through a strict 5-step pipeline:

1. **CLI coordinates** — `--lat <LAT> --lon <LON>` (must be paired; supports negative values such as `--lon -74.0060`)
2. **CLI city & country** — `--city <CITY> --country <COUNTRY>` (geocoded via Open-Meteo and cached for 30 days)
3. **Forced auto-detection** — `--auto` (uses `ipwho.is` IP geolocation, overriding any saved `[location]` in `config.toml`)
4. **Configured default** — `[location]` in `config.toml` (coordinates take precedence over city/country; partial pairs fail with exit code `3`)
5. **Automatic IP fallback** — detects approximate location and timezone from your public IP via `ipwho.is` (cached for 30 minutes)

```sh
# 100% offline: explicit coordinates + explicit IANA timezone + local Hijri (0 HTTP calls)
pray --lat 33.9652 --lon -86.0322 --tz America/Chicago --hijri-source local

# Explicit coordinates (timezone resolved via Open-Meteo and cached 30 days)
pray --lat 21.4225 --lon 39.8262

# Explicit city and country (country aliases like "UK" and "USA" are supported)
pray --city "London" --country "UK"

# Override a saved config location with live IP detection
pray --auto
```

## Timezone Resolution

1. Explicit override (`--tz` > `PRAY_TZ` > `location.timezone` in `config.toml`)
2. Timezone returned directly by Open-Meteo geocoding (`--city`/`--country`) or `ipwho.is` (`--auto` / IP fallback)
3. Cached Open-Meteo timezone lookup (`tz/{lat_4dp}_{lon_4dp}.json`, 30-day TTL)
4. Live Open-Meteo lookup (`https://api.open-meteo.com/v1/forecast?timezone=auto`)
5. Stale cached `tz/` entry if offline (displays `(offline — showing cached data)`)
6. Host system IANA timezone (with a warning on `stderr`, suppressed in `--oneline`)
7. `UTC` fallback (with a warning on `stderr`, suppressed in `--oneline`)

### Geocoding Disambiguation

When querying `--city` and `--country`, `pray` queries [Open-Meteo Geocoding](https://geocoding-api.open-meteo.com/v1/search), filters results matching the requested country name or ISO-3166-1 alpha-2 code (normalizing common shorthand like `UK` → `GB` and `USA` → `US`), and picks the highest-population match. The resolved region and country appear in the header (e.g., `London, England, United Kingdom`) so you can confirm the match. For locations in the United States (both IP auto-detection and geocoding), `United States` is omitted and the state is displayed instead (e.g., `Gadsden, Alabama`, `Austin, Texas`).

### Privacy & Offline Note

- **Prayer times are computed locally** on your machine — no third-party prayer-time API is contacted.
- By default, `pray` fetches the Gregorian month's adjusted Hijri calendar from AlAdhan (`https://api.aladhan.com/v1/gToHCalendar/{month}/{year}` — no coordinates sent) and caches it for 30 days under `hijri/`. When offline, it falls back to the stale cache or local tabular Hijri + `defaults.hijri_shift`. Pass `--hijri-source local` (or set `defaults.hijri_source = "local"`) to disable this request; `--oneline` never calls AlAdhan.
- When resolving `--city` / `--country`, `pray` queries Open-Meteo's keyless geocoding API (`https://geocoding-api.open-meteo.com/v1/search`) and caches the result for 30 days.
- When using explicit `--lat` / `--lon` without `--tz` or `location.timezone`, `pray` queries Open-Meteo (`https://api.open-meteo.com/v1/forecast?timezone=auto`) once and caches the timezone for 30 days.
- When no fixed location is supplied via CLI flags or `config.toml` (or when `--auto` is passed), `pray` sends an HTTPS request to `https://ipwho.is/` to detect your approximate location and timezone (cached for 30 minutes).
- To eliminate **all** outbound network traffic, set `location.lat`, `location.lon`, `location.timezone`, and `defaults.hijri_source = "local"` in `config.toml` (or pass `--lat`, `--lon`, `--tz`, and `--hijri-source local`).
