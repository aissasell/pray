---
title: Caching & Offline Resilience
description: How pray caches prayer schedules, geocoding lookups, and IP geolocation locally with automatic stale-cache fallback.
---

`pray` stores versioned JSON cache files under `$XDG_CACHE_HOME/pray/` (falling back to `~/.cache/pray/`).

## Envelope Format

Every cache file uses a schema-versioned JSON envelope:

```json
{
  "schema_version": 1,
  "fetched_at": 1797804945,
  "ttl_secs": 86400,
  "data": {}
}
```

## Cache Keys & TTLs

| Data Type | Path (under cache root) | TTL | Notes |
| --- | --- | --- | --- |
| Prayer schedule | `prayer/{lat_4dp}_{lon_4dp}_{YYYY-MM-DD}_{method}_{school}.json` | **24 hours** (`86400s`) | Coordinates rounded to 4 decimals (~11 m). Entries older than **7 days** are evicted opportunistically. |
| Geocoding lookup | `geo/{country_slug}_{city_slug}.json` | **30 days** (`2592000s`) | Slugs sanitized to lowercase ASCII alphanumeric + `-`. |
| IP geolocation | `ip/current.json` | **30 minutes** (`1800s`) | Short TTL so travel or VPN changes propagate quickly. |

## Automatic Stale-Cache Fallback

`pray` never deletes expired cache entries on read. Instead, every lookup returns one of three states:

- **`Fresh`** (`age < ttl_secs`) — served immediately with zero HTTP calls.
- **`Stale`** (`age >= ttl_secs`) — attempts a live refresh; if the request fails due to a transient error (offline, DNS/TLS error, timeout, HTTP `429`, or HTTP `5xx`), `pray` automatically serves the stale cached entry.
  - In the full view, a subtle footer note is shown: `(offline — showing cached data)`.
  - In `--oneline` mode, the offline footer is omitted so prompts stay clean.
- **`Miss`** (missing, corrupted JSON, or `schema_version` mismatch) — requires a live fetch.

Authentication failures (`HTTP 401` / `403`) **never** fall back to stale cache data and exit with code `3`.

## Bypassing the Cache (`--no-cache`)

Pass `--no-cache` to force a live fetch (skipping both fresh cache hits and stale-cache fallback). On success, the cache entry is updated with the fresh response.

```sh
# Immediately refresh IP geolocation (e.g., after toggling a VPN) and prayer data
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
