---
title: Usage & Locations
description: Learn how to view daily and extended prayer schedules, navigate dates, format times, and resolve locations.
---

## Daily Prayer Schedule

Running `pray` with no arguments shows:

- Resolved location label
- Gregorian and Hijri dates
- Calculation method, juristic school, and IANA timezone
- The 5 obligatory prayers (`Fajr`, `Dhuhr`, `Asr`, `Maghrib`, `Isha`) plus `Sunrise` (dimmed and labeled `(non-obligatory)`)
- An inline highlight and timezone-aware countdown for the next obligatory prayer

```sh
pray
```

### Post-Isha Wrap-Around

When the current time in the location's timezone is at or after today's `Isha`, `pray` automatically fetches tomorrow's schedule (from cache or the API) and displays the countdown to tomorrow's `Fajr`. If you are offline and tomorrow's schedule is not cached yet, today's schedule still prints cleanly with:

```text
Next: Fajr (tomorrow) — time unavailable offline
```

## Extended View (`--all` / `-a`)

Pass `--all` (or `-a`) to append two additional sections:

- **Auxiliary Times:** `Imsak`, `Sunset`, `Midnight`, `First Third`, and `Last Third`
- **Prohibited Times:** `Sunrise`, `Zawal` (mapped from upstream `noon`), and `Sunset` intervals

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

Because IslamicAPI requires latitude and longitude, `pray` resolves your location through a strict 5-step pipeline:

1. **CLI coordinates** — `--lat <LAT> --lon <LON>` (must be paired; supports negative values such as `--lon -74.0060`)
2. **CLI city & country** — `--city <CITY> --country <COUNTRY>` (geocoded client-side via Open-Meteo and cached for 30 days)
3. **Forced auto-detection** — `--auto` (uses IP geolocation, overriding any saved `[location]` in `config.toml`)
4. **Configured default** — `[location]` in `config.toml` (coordinates take precedence over city/country; partial pairs fail with exit code `3`)
5. **Automatic IP fallback** — detects approximate location from your public IP (cached for 30 minutes)

```sh
# Explicit coordinates
pray --lat 21.4225 --lon 39.8262

# Explicit city and country (country aliases like "UK" and "USA" are supported)
pray --city "London" --country "UK"

# Override a saved config location with live IP detection
pray --auto
```

### Geocoding Disambiguation

When querying `--city` and `--country`, `pray` queries [Open-Meteo Geocoding](https://geocoding-api.open-meteo.com/v1/search), filters results matching the requested country name or ISO-3166-1 alpha-2 code (normalizing common shorthand like `UK` → `GB` and `USA` → `US`), and picks the highest-population match. The resolved region and country appear in the header (e.g., `London, England, United Kingdom`) so you can confirm the match. For locations in the United States (both IP auto-detection and geocoding), `United States` is omitted and the state is displayed instead (e.g., `Gadsden, Alabama`, `Austin, Texas`).

### Privacy Note

- `pray` sends your resolved `lat` and `lon` to `https://islamicapi.com/api/v1/prayer-time/` to retrieve prayer times.
- When resolving `--city` / `--country`, `pray` queries Open-Meteo's keyless geocoding API (`https://geocoding-api.open-meteo.com/v1/search`) and caches the result for 30 days.
- When no fixed location is supplied via CLI flags or `config.toml` (or when `--auto` is passed), `pray` sends an HTTPS request to `https://ipwho.is/` to detect your approximate location from your IP (cached for 30 minutes).
- To avoid any IP-geolocation request, set fixed coordinates in `config.toml` or pass `--lat` / `--lon`.
