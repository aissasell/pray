---
title: Caching & Offline Resilience
description: How pray computes prayer times locally and caches timezone, geocoding, and IP lookups with automatic stale-cache fallback.
---

Because prayer times are calculated locally in pure Rust, **prayer schedules are never cached on disk** — changing your method, school, date, high-latitude rule, Hijri shift, or `[tune]` offsets takes effect instantly with zero network calls.

`pray` only caches network-backed metadata under `$XDG_CACHE_HOME/pray/` (falling back to `~/.cache/pray/`).

## Envelope Format

Every cache file uses a schema-versioned JSON envelope:

```json
{
  "schema_version": 1,
  "fetched_at": 1797804945,
  "ttl_secs": 2592000,
  "data": {}
}
```

## Cache Keys & TTLs

| Data Type | Path (under cache root) | TTL | Notes |
| --- | --- | --- | --- |
| Hijri monthly calendar | `hijri/{YYYY-MM}.json` | **30 days** (`2592000s`) | Full Gregorian month fetched from AlAdhan `gToHCalendar`. Falls back to stale cache or local tabular Hijri + `defaults.hijri_shift`. |
| Coordinate timezone | `tz/{lat_4dp}_{lon_4dp}.json` | **30 days** (`2592000s`) | Open-Meteo IANA timezone lookup for explicit `--lat`/`--lon`. Coordinates rounded to 4 decimals (~11 m). |
| Geocoding lookup | `geo/{country_slug}_{city_slug}.json` | **30 days** (`2592000s`) | Slugs sanitized to lowercase ASCII alphanumeric + `-`. Includes timezone metadata. |
| IP geolocation | `ip/current.json` | **30 minutes** (`1800s`) | `ipwho.is` lookup; short TTL so travel or VPN changes propagate quickly. |

## Automatic Stale-Cache Fallback

`pray` never deletes expired cache entries on read. Instead, every lookup returns one of three states:

- **`Fresh`** (`age < ttl_secs`) — served immediately with zero HTTP calls.
- **`Stale`** (`age >= ttl_secs`) — attempts a live refresh; if the request fails due to a transient error (offline, DNS/TLS error, timeout, HTTP `429`, or HTTP `5xx`), `pray` automatically serves the stale cached entry.
  - In the full view, a subtle footer note is shown: `(offline — showing cached data)`.
  - In `--oneline` mode, the offline footer is omitted so prompts stay clean.
- **`Miss`** (missing, corrupted JSON, or `schema_version` mismatch) — requires a live lookup. For coordinate timezone lookups (`tz/`), if Open-Meteo is unreachable on a cold miss, `pray` falls back to your host system timezone (or `UTC`) with a warning on `stderr`. For Hijri calendars (`hijri/`), a cold offline miss falls back silently to local tabular calculation + `defaults.hijri_shift`.

## Bypassing the Cache (`--no-cache`)

Pass `--no-cache` to force a live refresh (skipping both fresh cache hits and stale-cache fallback). On success, the cache entry is updated with the fresh response.

```sh
# Immediately refresh IP geolocation (e.g., after toggling a VPN)
pray --no-cache
```

## Managing the Cache

```sh
# Inspect cache path, entry counts by namespace, and total disk size
pray cache status

# Remove all cached JSON files
pray cache clear
```

Cache writes are atomic (temporary sibling file renamed into place), and unwritable cache directories never cause the main command to fail.
