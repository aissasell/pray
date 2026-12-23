---
title: CLI Options
description: Complete command-line reference for pray flags, subcommands, validation rules, and exit codes.
---

## Synopsis

```text
pray [OPTIONS] [COMMAND]

Commands:
  init                  Interactive first-run setup wizard (writes config.toml)
  config <SUBCOMMAND>   Inspect or update configuration
    show [--reveal]       Print effective merged configuration (masks api.key by default)
    path                  Print the resolved path to config.toml
    set <KEY> <VALUE>     Set a configuration key in config.toml
    unset <KEY>           Remove a configuration key from config.toml
  cache <SUBCOMMAND>    Inspect or manage the local disk cache
    status                Show cache directory, entry count, and total size
    clear                 Delete all cached files
  help [COMMAND]        Print help information
```

When invoked with no subcommand, `pray` prints today's prayer schedule.

## Root Options

| Flag | Value | Default | Env Var | Conflicts With | Description |
| --- | --- | --- | --- | --- | --- |
| `-c, --city` | `<CITY>` | — | — | `--lat`, `--lon`, `--auto` | City name to geocode (requires `--country`). |
| `-C, --country` | `<COUNTRY>` | — | — | `--lat`, `--lon`, `--auto` | Country name or ISO code to geocode (requires `--city`). |
| `--lat` | `<LAT>` | — | — | `--city`, `--country`, `--auto` | Latitude in decimal degrees (`-90.0..=90.0`; requires `--lon`). |
| `--lon` | `<LON>` | — | — | `--city`, `--country`, `--auto` | Longitude in decimal degrees (`-180.0..=180.0`; requires `--lat`). |
| `--auto` | flag | `false` | — | `--lat`, `--lon`, `--city`, `--country` | Force IP auto-detection, overriding saved `[location]`. |
| `-d, --date` | `<YYYY-MM-DD>` | today (loc tz) | — | `--tomorrow`, `--oneline` | Show prayer times for a specific Gregorian date. |
| `-t, --tomorrow` | flag | `false` | — | `--date`, `--oneline` | Show prayer times for tomorrow in the location's timezone. |
| `-m, --method` | `<METHOD>` | `mwl` | `PRAY_METHOD` | — | Calculation method slug or numeric ID. |
| `-s, --school` | `<SCHOOL>` | `shafi` | `PRAY_SCHOOL` | — | Juristic school for Asr: `shafi` (`standard`) or `hanafi`. |
| `-a, --all` | flag | `false` | — | `--oneline` | Include auxiliary times and prohibited prayer windows. |
| `--oneline` | flag | `false` | — | `--all`, `--tomorrow`, `--date` | Print a single compact line for shell prompts and status bars. |
| `--12h` | flag | `false` | `PRAY_TIME_FORMAT=12h` | `--24h` | Format times using 12-hour clock with AM/PM. |
| `--24h` | flag | `true` | `PRAY_TIME_FORMAT=24h` | `--12h` | Format times using 24-hour clock. |
| `--icons` | `auto`, `nerd`, `emoji`, `ascii`, `none` | `auto` | `PRAY_ICONS` | — | Icon set to use in terminal output. |
| `--color` | `auto`, `always`, `never` | `auto` | `NO_COLOR`, `CLICOLOR_FORCE` | — | When to emit ANSI color escape codes. |
| `--no-cache` | flag | `false` | — | — | Bypass cache reads and stale fallback; refresh cache on success. |
| `--api-key` | `<KEY>` | — | `ISLAMICAPI_KEY` | — | Override the IslamicAPI key for this invocation. |
| `-h, --help` | flag | — | — | — | Print help information. |
| `-V, --version` | flag | — | — | — | Print version information. |

:::caution
Passing `--api-key` on the command line may expose your key in shell history or process listings. Prefer `ISLAMICAPI_KEY` or `config.toml`.
:::

## Validation Rules

- `--lat` and `--lon` must be supplied together and be finite numbers within `-90.0..=90.0` and `-180.0..=180.0` (negative values like `--lon -86.0322` are supported).
- `--city` and `--country` must be supplied together and be non-empty after trimming.
- `--date` must be strictly zero-padded `YYYY-MM-DD` (for example, `2026-12-20`).
- `--oneline` cannot be combined with `--all`, `--tomorrow`, or `--date`.

## Exit Codes

| Code | Category | Examples |
| --- | --- | --- |
| `0` | Success | Prayer times displayed, or management subcommand succeeded. |
| `1` | Runtime / Network / API | DNS/TLS/timeout error, HTTP `429`/`5xx`, malformed JSON, I/O error. |
| `2` | CLI Usage / Validation | Conflicting flags, missing paired argument, out-of-range coordinates, invalid date, unknown config key. |
| `3` | Auth / Config | Missing API key, HTTP `401`/`403`, invalid `config.toml` syntax, partial `[location]`. |
| `4` | Location Resolution | Geocoding returned zero matches, IP geolocation provider failed or returned invalid data. |
