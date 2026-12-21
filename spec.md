# `pray` — Product & Functional Specification (v1)

> **Status:** Draft specification (v1.0.0)
> **Edition / Target:** Rust 2021 binary crate (`pray`)
> **Upstream API:** `https://islamicapi.com/api/v1`
> **Related docs:** [architecture.md](architecture.md) · [README.md](README.md)

---

## 1. Overview & Goals

`pray` is a fast, ergonomic Rust command-line tool that fetches Islamic prayer times from [IslamicAPI](https://islamicapi.com) (`https://islamicapi.com/api/v1`) and displays them in a clean, human-readable terminal format with optional colors and Nerd Font icons.

### Core Principles

1. **Instant startup:** Synchronous HTTP (`ureq` + `rustls`), no async runtime overhead, and local XDG disk caching keep repeat invocations instantaneous (`< 30 ms` warm cache).
2. **Flexible location discovery:** Works out of the box via IP auto-detection, while supporting explicit coordinates (`--lat` / `--lon`), explicit city/country (`--city` / `--country`), and saved defaults.
3. **Graceful terminal UX:** Rich colors and Nerd Font icons in interactive terminals, with clean fallbacks to `emoji`, `ascii`, `none`, and plain text when piped or when `NO_COLOR` is set.
4. **Secret safety:** The user's `islamicapi.com` API key is stored with restrictive file permissions, masked on display, and never leaked into error messages or URL logs.
5. **Clear separation of concerns:** The internal domain model is decoupled from upstream wire DTOs so future endpoints and schema adjustments stay isolated.

---

## 2. Scope

### 2.1 In Scope (v1)

- Default `pray` command displaying today's daily prayer schedule (5 obligatory prayers + `Sunrise`), next-prayer highlight and countdown, Hijri & Gregorian dates, and resolved location header.
- `--all` / `-a` flag adding auxiliary times (`Imsak`, `Sunset`, `Midnight`, `First Third`, `Last Third / Qiyam`) and **Prohibited Prayer Times** (`Sunrise`, `Zawal`, `Sunset` intervals).
- 24-hour time format by default, with `--12h` / `--24h` overrides.
- Date navigation: default today (in the resolved location's IANA timezone), `--tomorrow` / `-t`, and `--date <YYYY-MM-DD>` / `-d <YYYY-MM-DD>`.
- Location resolution pipeline: explicit coordinates, explicit city/country (geocoded client-side), forced `--auto` IP detection, saved config default, and automatic IP geolocation fallback.
- Layered configuration: CLI flags > environment variables > XDG `config.toml` > defaults.
- Calculation method (`--method` / `-m`) and juristic school (`--school` / `-s`).
- Output controls: `--icons <auto|nerd|emoji|ascii|none>` and `--color <auto|always|never>`.
- Management subcommands:
  - `pray init` — interactive setup wizard.
  - `pray config <show|path|set|unset>` — inspect and modify configuration.
  - `pray cache <status|clear>` — inspect and purge the local XDG cache.
- Local XDG disk cache with `--no-cache` bypass/refresh.

### 2.2 Out of Scope (Post-v1 Roadmap)

The following items are intentionally **not** part of v1 CLI commands or flags, but the architecture accommodates them cleanly:

- **v1.1 milestone:** Shell prompt & status-bar single-line mode (`--oneline` specified in [§11](#11-v11-milestone-shell-prompt--status-bar-mode)).
- Additional IslamicAPI v1 endpoints: Fasting / Ramadan schedule, Asma-ul-Husna (99 Names of Allah).
- Machine-readable output mode (`--json` for custom scripts / Waybar JSON modules).
- Monthly / multi-day calendar views.
- Shell completion generation (`bash`, `zsh`, `fish`).
- Background daemon, desktop notifications, or adhan audio playback.
- Full TUI, for prayers calendar with daily, weekly, monthly and yearly view. Random Quranic verses, Dhikr, Hadiths...

---

## 3. CLI Interface Specification

### 3.1 Command Synopsis

```text
pray [OPTIONS] [COMMAND]

Commands:
  init                  Interactive first-run setup wizard (writes config.toml)
  config <SUBCOMMAND>   Inspect or update configuration
    show [--reveal]       Print effective configuration (masks api_key by default)
    path                  Print the resolved path to config.toml
    set <KEY> <VALUE>     Set a configuration key in config.toml
    unset <KEY>           Remove a configuration key from config.toml
  cache <SUBCOMMAND>    Inspect or manage the local disk cache
    status                Show cache directory, entry count, and total size
    clear                 Delete all cached files
  help [COMMAND]        Print help information
```

When invoked with no subcommand, `pray` runs the daily prayer times view.

### 3.2 Options & Flags (Root Command)

| Short | Long | Value | Default | Env Var | Mutually Exclusive With | Description |
|---|---|---|---|---|---|---|
| `-c` | `--city` | `<CITY>` | — | — | `--lat`, `--lon`, `--auto` | City name to geocode (requires `--country`). |
| `-C` | `--country` | `<COUNTRY>` | — | — | `--lat`, `--lon`, `--auto` | Country name or ISO code to geocode (requires `--city`). |
| — | `--lat` | `<LAT>` | — | — | `--city`, `--country`, `--auto` | Latitude in decimal degrees (`-90.0..=90.0`; requires `--lon`). |
| — | `--lon` | `<LON>` | — | — | `--city`, `--country`, `--auto` | Longitude in decimal degrees (`-180.0..=180.0`; requires `--lat`). |
| — | `--auto` | flag | `false` | — | `--lat`, `--lon`, `--city`, `--country` | Force automatic IP geolocation, overriding any saved default location. |
| `-d` | `--date` | `<YYYY-MM-DD>` | today (loc tz) | — | `--tomorrow` | Show prayer times for a specific Gregorian date. |
| `-t` | `--tomorrow` | flag | `false` | — | `--date` | Show prayer times for tomorrow (in the resolved location's timezone). |
| `-m` | `--method` | `<METHOD>` | `mwl` | `PRAY_METHOD` | — | Astronomical calculation method (slug or numeric ID; see §6.2). |
| `-s` | `--school` | `<SCHOOL>` | `shafi` | `PRAY_SCHOOL` | — | Juristic school for Asr: `shafi` (alias `standard`) or `hanafi`. |
| `-a` | `--all` | flag | `false` | — | — | Include auxiliary times and prohibited prayer times. |
| — | `--12h` | flag | `false` | `PRAY_TIME_FORMAT=12h` | `--24h` | Format times using 12-hour clock with AM/PM. |
| — | `--24h` | flag | `true` | `PRAY_TIME_FORMAT=24h` | `--12h` | Format times using 24-hour clock. |
| — | `--icons` | `<MODE>` | `auto` | `PRAY_ICONS` | — | Icon set: `auto`, `nerd`, `emoji`, `ascii`, `none`. |
| — | `--color` | `<WHEN>` | `auto` | `NO_COLOR`, `CLICOLOR_FORCE` | — | Color output: `auto`, `always`, `never`. |
| — | `--no-cache` | flag | `false` | — | — | Bypass cache reads and refresh cached entries on success. |
| — | `--api-key` | `<KEY>` | — | `ISLAMICAPI_KEY` | — | Override the `islamicapi.com` API key for this invocation. |
| `-h` | `--help` | flag | — | — | — | Print help summary and exit. |
| `-V` | `--version` | flag | — | — | — | Print version and exit. |

> **Security note:** Passing `--api-key` on the command line may expose the key in shell history or process listings (`ps`). Prefer `ISLAMICAPI_KEY` or `config.toml`.

### 3.3 Validation Rules

All CLI validation failures exit with status code `2` and print a concise, actionable message to `stderr`:

- `--lat` and `--lon` must be supplied together. Negative numbers (e.g., `--lon -74.0060`) must parse cleanly without being mistaken for flags.
- Latitude must be finite and within `-90.0..=90.0`; longitude must be finite and within `-180.0..=180.0`.
- `--city` and `--country` must be supplied together and must be non-empty after trimming whitespace.
- Location groups are mutually exclusive: `{--lat, --lon}` vs `{--city, --country}` vs `--auto`.
- `--date` must strictly match `YYYY-MM-DD` and represent a valid calendar date.
- `--date` and `--tomorrow` are mutually exclusive.
- `--12h` and `--24h` are mutually exclusive.
- `--method` must match a supported slug (case-insensitive) or a valid positive integer ID.
- `--school` must be `shafi`, `standard` (normalized to `shafi`), or `hanafi` (case-insensitive).
- `--icons` must be one of `auto`, `nerd`, `emoji`, `ascii`, `none`.
- `--color` must be one of `auto`, `always`, `never`.

---

## 4. Configuration & Authentication Specification

### 4.1 Precedence Hierarchy

Settings are resolved in strict order from highest to lowest priority:

1. **CLI flags** (e.g., `--method isna`, `--api-key ...`)
2. **Environment variables**:
   - `ISLAMICAPI_KEY`
   - `PRAY_METHOD`
   - `PRAY_SCHOOL`
   - `PRAY_TIME_FORMAT` (`24h` or `12h`)
   - `PRAY_ICONS` (`auto`, `nerd`, `emoji`, `ascii`, `none`)
   - `NO_COLOR` (standard: any non-empty value disables color when `--color=auto`)
   - `CLICOLOR_FORCE` (standard: non-zero/non-empty forces color when `--color=auto` and `NO_COLOR` is unset)
3. **Config file** at `$XDG_CONFIG_HOME/pray/config.toml` (fallback: `~/.config/pray/config.toml`, resolved via the `directories` crate on Linux, macOS, and Windows).
4. **Built-in defaults** (`method = "mwl"`, `school = "shafi"`, `time_format = "24h"`, `icons = "auto"`, `color = "auto"`).

### 4.2 `config.toml` Schema

All keys are optional; missing keys fall back to built-in defaults (except `api.key`, which is required to query IslamicAPI).
Running `pray` when api.key is undefined prints a message to inform the user to generate an api key at: https://islamicapi.com/dashboard/api-key/
```toml
[api]
# Required (unless ISLAMICAPI_KEY or --api-key is set).
key = "your_islamicapi_key"

[location]
# Option A: fixed coordinates (takes precedence over city/country if both are set)
# lat = 51.5074
# lon = -0.1278
# label = "London, United Kingdom"   # Optional human-readable display name

# Option B: city and country (geocoded client-side and cached)
# city = "London"
# country = "United Kingdom"

# If neither Option A nor Option B is set, pray auto-detects via IP geolocation.

[defaults]
method = "mwl"          # Calculation method slug or numeric ID
school = "shafi"        # "shafi" (alias "standard") or "hanafi"
time_format = "24h"     # "24h" or "12h"
icons = "auto"          # "auto", "nerd", "emoji", "ascii", or "none"
color = "auto"          # "auto", "always", or "never"
```

### 4.3 Subcommand Behavior

#### `pray init`

Interactive terminal wizard that prompts for:

1. **IslamicAPI key** (read without echoing if supported, or clearly warned; non-empty validation; link printed to `https://islamicapi.com`).
2. **Default location strategy**:
   - Auto-detect via IP on each run (leave `[location]` unset),
   - Enter city & country (optionally verified via geocoding), or
   - Enter explicit latitude & longitude.
3. **Calculation method** (default `mwl`).
4. **Juristic school** (`shafi` or `hanafi`, default `shafi`).
5. **Time format** (`24h` or `12h`, default `24h`).
6. **Icon style** (`auto`, `nerd`, `emoji`, `ascii`, `none`, default `auto`).

Writes `config.toml` atomically, creates parent directories if needed, and sets file permissions to `0600` on Unix systems. If a config file already exists, asks for confirmation before overwriting.

#### `pray config`

- `pray config path` — prints the resolved absolute path to `config.toml` (even if the file does not exist yet).
- `pray config show [--reveal]` — prints the effective merged configuration (with source hints such as `config`, `env`, or `default`). `api.key` is masked to the last 4 characters (e.g., `****abcd`, or `****` if length `<= 4`) unless `--reveal` is passed.
- `pray config set <KEY> <VALUE>` — validates the key and value (using dot notation, e.g., `api.key`, `location.city`, `location.country`, `location.lat`, `location.lon`, `location.label`, `defaults.method`, `defaults.school`, `defaults.time_format`, `defaults.icons`, `defaults.color`) and updates `config.toml` atomically while preserving `0600` permissions on Unix. Rejects unknown keys with exit code `2`.
- `pray config unset <KEY>` — removes the specified key from `config.toml` if present; errors on unknown keys with exit code `2`.

### 4.4 Security & Redaction Rules

- `config.toml` is created/updated with mode `0600` on Unix.
- On Unix, if an existing `config.toml` has group or world read permissions, `pray` may print a one-line warning to `stderr` suggesting `chmod 600`.
- Raw `api_key` values MUST NEVER appear in:
  - error messages,
  - debug/HTTP error URLs written to `stderr`,
  - `pray config show` output without `--reveal`,
  - cache file names or cache file payloads.

---

## 5. Location Resolution Specification

Because `islamicapi.com` accepts geographic coordinates (`lat`, `lon`), `pray` resolves locations through the following strict 5-step pipeline:

1. **CLI explicit coordinates:** If `--lat` and `--lon` are provided, use them directly. Display label defaults to formatted coordinates (e.g., `21.4225, 39.8262`).
2. **CLI explicit city & country:** If `--city` and `--country` are provided, geocode them via the `Geocoder` adapter (cached 30 days).
3. **Forced IP auto-detection:** If `--auto` is provided, resolve location via the `IpLocator` adapter (cached 30 minutes), ignoring any saved `[location]` in `config.toml`.
4. **Configured default location:**
   - If `location.lat` and `location.lon` are both set in `config.toml`, use them (with `location.label` if set, otherwise formatted coordinates).
   - Else if `location.city` and `location.country` are set, geocode them via `Geocoder` (cached 30 days).
   - If only one of `(lat, lon)` or one of `(city, country)` is present in `config.toml`, fail with exit code `3` (config error).
5. **Automatic IP geolocation fallback:** If none of steps 1–4 apply, resolve location via `IpLocator` (cached 30 minutes).

### 5.1 Geocoding (`[city, country]`)

- **Default provider:** Open-Meteo Geocoding API (`https://geocoding-api.open-meteo.com/v1/search`), keyless HTTPS.
- **Query normalization:** Trim whitespace, lowercase, collapse internal spaces when building the cache key. Pass the city name to the search endpoint and filter/rank results matching the requested country name or ISO-3166-1 alpha-2 code.
- **Disambiguation:** When multiple results match the city and country, select the highest-ranked match (by provider relevance / population). Include the resolved admin region and country in the display label when available (e.g., `London, Greater London, United Kingdom`) so the user can verify the match.
- **Zero matches:** Return exit code `4` with an actionable error suggesting checking spelling or passing `--lat` / `--lon` directly.

### 5.2 IP Auto-Geolocation & Privacy

- **Default provider:** `https://ipwho.is/` (keyless HTTPS returning `latitude`, `longitude`, `city`, `country`, and `timezone`).
- **Privacy disclosure:** An HTTPS request to the IP geolocation provider is made **only** when auto-detection runs (step 3 or step 5, and only when the 30-minute IP cache is missing, expired, or bypassed with `--no-cache`). Users who do not want their IP sent to a third-party geolocation service can set a fixed location in `config.toml` or pass `--lat`/`--lon` or `--city`/`--country`.
- **VPN/travel note:** Because the IP cache TTL is 30 minutes, users who change networks or VPN endpoints can pass `--no-cache` to immediately refresh their detected location.
- **Failure handling:** If IP geolocation fails (offline, rate-limited, malformed response, or provider reports failure), exit with code `4` and suggest supplying `--city`/`--country` or `--lat`/`--lon`.

---

## 6. Upstream API Contract & Domain Model

### 6.1 Endpoint & Request Parameters

- **Base URL:** `https://islamicapi.com/api/v1`
- **v1 Endpoint:** `GET /prayer-time/`
- **Query parameters:**
  - `api_key` (required, string): User's IslamicAPI key.
  - `lat` (required, float): Latitude in decimal degrees.
  - `lon` (required, float): Longitude in decimal degrees.
  - `method` (optional, integer): Calculation method ID (e.g., `2` = ISNA, `3` = MWL).
  - `school` (optional, integer): Juristic school for Asr (`1` = Shafi/Standard, `2` = Hanafi).
  - `date` (optional, string): Target Gregorian date (`YYYY-MM-DD`).
- **Required header:** `Accept: application/json`

> **Verified Live Wire Schema:** Verified against `GET https://islamicapi.com/api/v1/prayer-time/`:
> - Top-level envelope: `code` (integer, e.g., `200`), `status` (string, e.g., `"success"`), `data` (object).
> - `data.times`: PascalCase keys (`Fajr`, `Sunrise`, `Dhuhr`, `Asr`, `Sunset`, `Maghrib`, `Isha`, `Imsak`, `Midnight`, `Firstthird`, `Lastthird`), values in `"HH:MM"`.
> - `data.date`: `readable`, `timestamp`, `hijri` (`date`, `day`, `weekday.{en,ar}`, `month.{number,en,ar,days}`, `year`, `designation.{abbreviated,expanded}`), `gregorian` (`date`, `day`, `weekday.en`, `month.{number,en}`, `year`, `designation.{abbreviated,expanded}`).
> - `data.prohibited_times`: `{ sunrise: { start, end }, noon: { start, end }, sunset: { start, end } }` (wire key `noon` maps to domain `zawal`).
> - `data.timezone`: `{ name, utc_offset, abbreviation }` (e.g., `"America/Chicago"`, `"-06:00"`, `"CST"`).
> - `data.qibla`: `{ direction: { degrees, from, clockwise }, distance: { value, unit } }` (present in the response; ignored in the v1 default view).

### 6.2 Supported Calculation Methods

`--method` / `defaults.method` accepts any of the following case-insensitive slugs (or a raw numeric method ID passed through to the API):

| Slug | Method / Authority |
|---|---|
| `mwl` | Muslim World League *(default)* |
| `isna` | Islamic Society of North America |
| `egypt` | Egyptian General Authority of Survey |
| `makkah` | Umm Al-Qura University, Makkah |
| `karachi` | University of Islamic Sciences, Karachi |
| `tehran` | Institute of Geophysics, University of Tehran |
| `jafari` | Shia Ithna-Ashari (Leva Institute, Qum) |
| `gulf` | Gulf Region |
| `kuwait` | Kuwait |
| `qatar` | Qatar |
| `singapore` | Majlis Ugama Islam Singapura |
| `france` | Union des Organisations Islamiques de France |
| `turkey` | Diyanet Isleri Baskanligi |
| `russia` | Spiritual Administration of Muslims of Russia |
| `moonsighting` | Moonsighting Committee Worldwide |
| `dubai` | Dubai |
| `jakim` | JAKIM (Malaysia) |
| `tunisia` | Tunisia |
| `algeria` | Algeria |
| `kemenag` | KEMENAG (Indonesia) |
| `morocco` | Morocco |
| `portugal` | Comunidade Islamica de Lisboa |
| `jordan` | Ministry of Awqaf, Jordan |

### 6.3 Canonical Domain Model

Independent of JSON wire keys, the application operates on these canonical domain types:

- **`PrayerSchedule`**:
  - `date: DateInfo` — Gregorian date (`NaiveDate`) and Hijri date (`day`, `month_number`, `month_name_en`, `month_name_ar`, `year`, designation).
  - `timezone: String` — IANA timezone identifier (e.g., `Europe/London`, `America/Chicago`).
  - `times: PrayerTimes` — obligatory prayers (`fajr`, `dhuhr`, `asr`, `maghrib`, `isha`), `sunrise`, and optional auxiliary times (`imsak`, `sunset`, `midnight`, `first_third`, `last_third`).
  - `prohibited_times: Option<ProhibitedTimes>` — intervals for `sunrise`, `zawal`, and `sunset`, each having `start` and `end` times.
  - `method_label: String` & `school: JuristicSchool`.
- **`JuristicSchool`**: `Shafi` (default, alias `standard`) | `Hanafi`.

### 6.4 Upstream Error Handling

| Condition | Exit Code | User-Facing Message Behavior |
|---|---|---|
| Missing API key | `3` | Prompt user to run `pray init` or set `ISLAMICAPI_KEY`. |
| HTTP `401` / `403` | `3` | Invalid or unauthorized API key; do not print the key or full URL. |
| HTTP `429` | `1` | Rate limit reached; suggest waiting and/or using cached data. |
| HTTP `5xx` | `1` | Upstream service error with HTTP status code only. |
| Network / DNS / TLS / timeout | `1` | Clear connection/timeout error with redacted URL (no `api_key`). |
| Malformed JSON / unexpected schema | `1` | Parse error noting upstream response format did not match expected schema. |

---

## 7. Output & Terminal UX Specification

### 7.1 Default View vs `--all` View

**Default view (`pray`):**
- Header: resolved location label, Gregorian date, Hijri date, timezone abbreviation/name, method & school summary.
- Main table: the 5 obligatory prayers (`Fajr`, `Dhuhr`, `Asr`, `Maghrib`, `Isha`) plus `Sunrise` (visually dimmed/labeled to distinguish it from obligatory prayers).
- Next-prayer highlight & countdown (only when viewing today in the location's timezone): highlights the upcoming obligatory prayer and displays a countdown next to the prayer (e.g., `Next in 1h 42m`).

**Extended view (`pray --all` / `-a`):**
- Everything in the default view, plus:
- **Auxiliary times** section (for fields provided by the API): `Imsak`, `Sunset`, `Midnight`, `First Third`, `Last Third (Qiyam)`.
- **Prohibited times** section (when returned by the API): `Sunrise` window, `Zawal` window, and `Sunset` window with `start – end` ranges.

### 7.2 Visual Mockups

**Nerd Font + Color Mode (interactive TTY, default 24h):**

```text
  󰍎 London, United Kingdom
  󰃭 Sun, 20 Dec 2026  ·  10 Rajab 1448 AH
  󰒓 MWL · Shafi · Europe/London

  ──────────────────────────────────────────
  󰖜  Fajr        06:12
  󰖚  Sunrise     08:03   (non-obligatory)
  󰖙  Dhuhr       12:00
  󰖕  Asr         13:41   ◀ next (in 1h 24m)
  󰖛  Maghrib     15:54
  󰖔  Isha        17:44
  ──────────────────────────────────────────
```

**ASCII Fallback Mode (`--icons ascii`, no color / piped stdout):**

```text
  Location : London, United Kingdom
  Date     : Sun, 20 Dec 2026  |  10 Rajab 1448 AH
  Settings : MWL | Shafi | Europe/London

  ------------------------------------------
  [F] Fajr        06:12
  [R] Sunrise     08:03   (non-obligatory)
  [D] Dhuhr       12:00
  [A] Asr         13:41   <-- next (in 1h 24m)
  [M] Maghrib     15:54
  [I] Isha        17:44
  ------------------------------------------
```

### 7.3 Time Formatting

- **24-hour (`--24h`, default):** `HH:MM` with leading zero (e.g., `05:08`, `17:44`).
- **12-hour (`--12h`):** `h:MM AM/PM` or `hh:MM AM/PM` consistently aligned (e.g., ` 5:08 AM`, ` 5:44 PM`).

### 7.4 Next-Prayer & Countdown Rules

1. **Timezone accuracy:** "Now" and "today" are always evaluated in the resolved location's IANA timezone (`chrono-tz`), **not** blindly the host system's local timezone.
2. **Today-only:** If the user passes `--tomorrow` or `--date` for any date other than today in the location's timezone, no row is highlighted as "next" and no countdown is shown.
3. **Obligatory prayers only:** The "next prayer" target is strictly one of the 5 obligatory prayers (`Fajr`, `Dhuhr`, `Asr`, `Maghrib`, `Isha`); `Sunrise` is never highlighted as the next obligatory prayer.
4. **Post-Isha wrap-around:** If the current time in the location's timezone is at or after today's `Isha`, `pray` targets **tomorrow's `Fajr`**:
   - Fetches tomorrow's schedule from cache or the API.
   - Displays `Next: Fajr (tomorrow) in Xh Ym`.
   - If fetching tomorrow's schedule fails (e.g., offline without tomorrow cached), still renders today's schedule cleanly with a brief note (`Next: Fajr (tomorrow) — time unavailable offline`) rather than failing the command.
5. **Countdown format:**
   - `>= 1h`: `in Xh Ym` (e.g., `in 1h 24m`; omit `0m` if exact hour).
   - `< 1h` and `>= 1m`: `in Ym`.
   - `< 1m`: `in <1m`.

### 7.5 Icon Table

Nerd Font glyphs use standard Material Design Icons codepoints (present in Nerd Fonts v3+). Column alignment MUST compute display width with `unicode-width` so Nerd Font glyphs and wide emojis stay aligned.

| Element | `nerd` (Codepoint) | `emoji` | `ascii` | `none` |
|---|---|---|---|---|
| Location | `U+F034E` (map-marker) | `📍` | `Location:` | *(omitted)* |
| Calendar / Date | `U+F00ED` (calendar) | `📅` | `Date:` | *(omitted)* |
| Settings / Method | `U+F0493` (cog) | `⚙️` | `Settings:` | *(omitted)* |
| Fajr | `U+F059C` (weather-sunset-up) | `🌅` | `[F]` | *(omitted)* |
| Sunrise | `U+F059A` (weather-sunset) | `🌄` | `[R]` | *(omitted)* |
| Dhuhr | `U+F0599` (weather-sunny) | `☀️` | `[D]` | *(omitted)* |
| Asr | `U+F0595` (weather-partly-cloudy) | `🌤️` | `[A]` | *(omitted)* |
| Maghrib | `U+F059B` (weather-sunset-down) | `🌇` | `[M]` | *(omitted)* |
| Isha | `U+F0594` (weather-night) | `🌙` | `[I]` | *(omitted)* |
| Auxiliary / Qiyam | `U+F0594` / `U+F0150` (clock) | `🕰️` | `[*]` | *(omitted)* |
| Prohibited time | `U+F00AD` (block-helper) | `⛔` | `[!]` | *(omitted)* |
| Next indicator | `U+F004D` / `◀` | `◀` | `<--` | `<--` |

### 7.6 Color & TTY Degradation Rules

- **`--color=auto` (default):**
  1. If `NO_COLOR` is set and non-empty → disable color.
  2. Else if `CLICOLOR_FORCE` is set and non-empty and not `"0"` → enable color.
  3. Else enable color iff `stdout` is an interactive terminal (`std::io::IsTerminal`).
- **`--color=always`:** Force ANSI color output even when piped.
- **`--color=never`:** Disable ANSI color output regardless of environment or TTY.
- **`--icons=auto` (default):**
  - On an interactive TTY: use the configured icon style (or `nerd` if unset).
  - On a non-TTY (piped/redirected `stdout`): degrade `auto` to `ascii` (unless the user explicitly passes `--icons nerd|emoji|none`).

---

## 8. Caching Specification

### 8.1 Directory & Envelope Format

Cache directory: `$XDG_CACHE_HOME/pray/` (fallback: `~/.cache/pray/`, resolved via `directories`).

Every cache file uses a versioned JSON envelope:

```json
{
  "schema_version": 1,
  "fetched_at": 1797804945,
  "ttl_secs": 86400,
  "data": {}
}
```

### 8.2 Cache Keys & TTLs

| Data Type | Relative Path | TTL | Eviction / Notes |
|---|---|---|---|
| Prayer schedule | `prayer/{lat_4dp}_{lon_4dp}_{YYYY-MM-DD}_{method}_{school}.json` | **24 hours** (`86400s`) | Coordinates rounded to 4 decimal places (~11 m). Stale files older than **7 days** are automatically evicted opportunistically. |
| Geocoding lookup | `geo/{normalized_country}_{normalized_city}.json` | **30 days** (`2592000s`) | Slugs lowercase alphanumeric with `-` separators to prevent path traversal. |
| IP geolocation | `ip/current.json` | **30 minutes** (`1800s`) | Short TTL so travel or VPN changes propagate quickly. |

### 8.3 Operational Semantics

- **Automatic stale-cache fallback (root offline resilience):** Expired cache entries are retained on disk (not deleted on expiry) until overwritten by a fresh fetch or evicted (`> 7 days` for `prayer/`). If a cache entry is expired and the live HTTP request fails (offline, DNS/TLS error, timeout, or HTTP `429`/`5xx`), `pray` automatically falls back to the stale cached entry for `ip`, `geo`, and matching `prayer` entries without requiring any extra CLI flag. In the default full view, a subtle footer note (e.g., `(offline — showing cached data)`) indicates stale data is displayed. `pray` only exits with code `1`/`4` when offline and no usable cached entry exists.
- **`--no-cache`:** Enforces a live fetch by skipping both fresh cache reads and stale-cache fallback; successful responses overwrite the existing cache entry.
- **Atomic writes:** Cache files are written to a temporary file inside the target directory and atomically renamed into place so crashes never leave half-written JSON.
- **Corruption & version mismatch:** If a cache file cannot be read, fails JSON deserialization, or has a different `schema_version`, it is silently treated as a cache miss and overwritten on the next successful fetch (never failing the command).
- **Cache write failure:** If the cache directory is read-only or unwritable, `pray` still prints the live result (with no hard failure).
- **`pray cache status`:** Prints cache directory path, total entry count (grouped by `prayer`, `geo`, `ip`), and total size on disk.
- **`pray cache clear`:** Deletes all cached files under the `pray` cache directory and prints a brief summary of removed entries.

---

## 9. Error Handling & Exit Codes

| Exit Code | Category | Examples |
|---|---|---|
| `0` | Success | Prayer times printed; `init`, `config`, or `cache` subcommand succeeded. |
| `1` | Runtime / Network / API Error | DNS/TLS/timeout failure, HTTP `429`/`5xx`, malformed JSON, unexpected I/O error. |
| `2` | CLI Usage / Validation Error | Invalid flag combination, `--lat` without `--lon`, out-of-range coordinates, invalid `--date`, unknown `config set` key. |
| `3` | Auth / Config Error | Missing API key, HTTP `401`/`403`, invalid `config.toml` syntax, partial `[location]` in config. |
| `4` | Location Resolution Error | Geocoding returned zero matches, IP geolocation provider failed or returned invalid data. |

All errors are written to `stderr` with a short headline, cause, and (where helpful) a concrete next step — never a raw Rust panic or backtrace.

---

## 10. Non-Functional Requirements & Acceptance Criteria

- **Performance:** Warm-cache execution completes in `< 30 ms` on typical desktop hardware.
- **Network timeouts:** HTTP connect timeout `5s`, read timeout `10s`.
- **Cross-platform:** Linux, macOS, and Windows (pure-Rust TLS via `rustls`, no OpenSSL system dependency).
- **Code quality gates:**
  - Zero `unwrap()` in production code.
  - Zero `unsafe` code.
  - Passes `cargo fmt --check`, `cargo clippy --all-targets --all-features`, `cargo test`, and `cargo test --doc`.
- **Acceptance criteria for v1:**
  1. `pray` with only `ISLAMICAPI_KEY` set auto-detects location, fetches today's schedule, highlights the next obligatory prayer with an accurate timezone-aware countdown, and caches results.
  2. `pray --city "London" --country "UK"` and `pray --lat 21.4225 --lon 39.8262` work and correctly override config defaults.
  3. `pray --auto` overrides a saved config location.
  4. `pray --all`, `--12h`, `--tomorrow`, `--date YYYY-MM-DD`, `--method`, `--school`, `--icons`, `--color`, and `--no-cache` all behave as specified above.
  5. After `Isha`, `pray` wraps around to tomorrow's `Fajr` (and degrades gracefully if offline).
  6. `pray init`, `pray config show` (masked by default), `pray config path`, `pray config set`, `pray config unset`, `pray cache status`, and `pray cache clear` all work cleanly.
  7. Piped output disables color and degrades `--icons auto` to `ascii`; `NO_COLOR=1` disables color on TTYs.
  8. No secret `api_key` ever appears in error output, default `pray config show`, or cache files.
  9. When offline or when upstream returns `429`/`5xx` and an expired cache entry exists (without `--no-cache`), `pray` automatically serves the stale cached entry with an offline notice rather than failing.

---

## 11. v1.1 Milestone: Shell Prompt & Status-Bar Mode

> **Target release:** v1.1 (planned — **not** part of the v1.0 CLI flags in §3.2)

Adds a single-line output mode designed for shell prompts (such as [Starship](https://starship.rs) and Oh My Posh) and status bars (`tmux`, Waybar, Polybar).

### 11.1 CLI Flag

- Root flag: `--oneline`. No extra subcommand is introduced.
- Mutually exclusive with `--all`, `--tomorrow`, and `--date`.

### 11.2 Output Contract

- Emits exactly **one line** with no borders, headers, or extra blank lines:
  - `nerd` mode: `󰖕 Asr in 1h 24m`
  - `ascii` mode: `[A] Asr in 1h 24m`
  - `none` mode: `Asr in 1h 24m`
- Displays today's next obligatory prayer in the resolved location's IANA timezone, including post-Isha wrap-around to tomorrow's `Fajr` (e.g., `󰖜 Fajr in 7h 12m`).
- Respects `--12h`/`--24h`, `--icons` (default `auto` degrades to `ascii` when piped, so prompt configs using Nerd Fonts should pass `--icons nerd`), and `--color` (default `auto` emits no ANSI codes when piped so the prompt applies its own styling).

### 11.3 Prompt-Safe Behavior (No Extra Flags)

Because prompts invoke `pray` on a tight budget, `--oneline` automatically applies three prompt-safe behaviors without requiring `--cache-only` or `--timeout` flags:

1. **Inherits root stale-cache fallback (§8.3):** Fresh cache hits complete in `< 30 ms`; expired entries fall back silently to stale cached data when offline or rate-limited.
2. **Tightened internal HTTP budget:** Uses a `300 ms` request timeout (well inside Starship's default `500 ms` `command_timeout`) so a slow refresh never stalls the shell prompt.
3. **Silent on unrecoverable failure:** On a cold cache miss with no network/valid response, suppresses `stderr`, writes empty `stdout`, and exits non-zero so Starship cleanly hides the module instead of printing an error message into the prompt.

### 11.4 Starship Integration Contract

In `~/.config/starship.toml`:

```toml
# Place $custom.pray wherever you want in your prompt format
format = "$directory$git_branch$custom.pray$character"

[custom.pray]
command = "pray --oneline --icons nerd"
when = true
style = "bold cyan"
format = "[$output]($style) "
```

To let Starship render a fixed symbol instead of per-prayer Nerd Font icons, pass `--icons none` and set `symbol = "󰖔 "` with `format = "[$symbol$output]($style) "`.
