# `pray` — Software Architecture

> **Status:** Draft architecture (v1.0.0)
> **Edition / Runtime:** Rust 2021 · Synchronous (`ureq` + `rustls`, no Tokio)
> **Related docs:** [spec.md](spec.md) · [README.md](README.md)

---

## 1. High-Level Architecture & Data Flow

`pray` is structured as a **library crate (`src/lib.rs`) + thin binary entrypoint (`src/main.rs`)**. All business logic, configuration merging, caching, API translation, and terminal rendering live in the library and depend on small traits rather than concrete I/O, enabling deterministic offline unit and integration tests.

```mermaid
flowchart TD
    A["CLI Args (clap derive)"] --> B["Config Merger (CLI > Env > config.toml > Defaults)"]
    B --> C{"Command Dispatch"}
    C -->|"init"| I["Interactive Init Wizard (writes config.toml 0600)"]
    C -->|"config"| G["Config Subcommand (show / path / set / unset)"]
    C -->|"cache"| K["Cache Subcommand (status / clear)"]
    C -->|"default (prayer times)"| D["Location Resolver"]

    subgraph LOC["Location Resolution"]
        D --> L1["CLI --lat/--lon"]
        D --> L2["CLI --city/--country -> Geocoder"]
        D --> L3["CLI --auto -> IpLocator"]
        D --> L4["Config Default (coords or city/country)"]
        D --> L5["Fallback -> IpLocator"]
    end

    L2 <--> CACHE["XDG JSON CacheStore"]
    L3 <--> CACHE
    L4 <--> CACHE
    L5 <--> CACHE

    LOC --> E["Prayer Service"]
    E <--> CACHE
    E --> F["IslamicAPI Client (HTTP + DTO Anti-Corruption Layer)"]
    F --> H["Schedule Analyzer (chrono-tz, next prayer, post-Isha wrap-around)"]
    H --> R["Terminal Renderer (IconSet, owo-colors, unicode-width, TTY)"]
    R --> O["stdout"]
```

---

## 2. Module & Directory Layout

```text
pray/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── spec.md
├── architecture.md
├── src/
│   ├── main.rs               # Thin entrypoint: parse CLI, wire prod adapters, map ExitCode
│   ├── lib.rs                # Public module re-exports for integration tests
│   ├── app.rs                # Top-level orchestration (run_prayer, init, config, cache)
│   ├── cli.rs                # clap v4 derive structs, enums, mutual exclusion & arg validation
│   ├── config.rs             # PartialConfig, ResolvedConfig, XDG path, TOML load/save (0600)
│   ├── error.rs              # PrayError (thiserror), SecretString/redaction, ExitCode mapping
│   ├── cache.rs              # CacheStore trait, FsCacheStore, CacheEnvelope<T>, atomic writes
│   ├── http.rs               # HttpClient trait, UreqHttpClient (rustls, timeouts, redaction)
│   ├── clock.rs              # Clock trait & SystemClock (deterministic time in tests)
│   ├── domain/
│   │   ├── mod.rs
│   │   ├── location.rs       # Coordinates (validated), Location, LocationSource
│   │   ├── prayer.rs         # PrayerSchedule, PrayerTimes, ProhibitedTimes, DateInfo, HijriDate
│   │   ├── options.rs        # CalculationMethod, JuristicSchool, TimeFormat, IconMode, ColorMode
│   │   └── schedule.rs       # Timezone parsing, DST handling, NextPrayerInfo & countdown math
│   ├── location/
│   │   ├── mod.rs            # LocationResolver orchestrating the 5-step precedence pipeline
│   │   ├── geocoder.rs       # Geocoder trait & OpenMeteoGeocoder adapter
│   │   └── ip.rs             # IpLocator trait & IpWhoIsLocator adapter
│   ├── api/
│   │   ├── mod.rs            # PrayerProvider trait & IslamicApiClient
│   │   └── dto.rs            # Wire DTOs + TryFrom<...> anti-corruption mapping to domain types
│   └── render/
│       ├── mod.rs            # Renderer writing to impl std::io::Write
│       ├── icons.rs          # IconSet lookup for nerd / emoji / ascii / none
│       └── theme.rs          # owo-colors styling & NO_COLOR / CLICOLOR_FORCE / TTY resolution
└── tests/
    ├── cli_validation.rs     # CLI flag rules, mutual exclusions, exit codes (assert_cmd)
    ├── prayer_flow.rs        # End-to-end offline tests with fake HttpClient & TempDir cache
    └── render_output.rs      # Snapshot-style checks across nerd/emoji/ascii/none & color modes
```

### Dependency Rules

- `domain/` MUST have **zero** dependencies on `http`, `api`, `cache`, `cli`, `config`, or `render`.
- `api/dto.rs` is the **only** module allowed to know `islamicapi.com` JSON field names.
- `location/geocoder.rs` and `location/ip.rs` depend only on `http`, `domain`, and `error`.
- `render/` depends only on `domain`, `error`, and terminal-styling crates; it writes strictly to `impl std::io::Write` (never directly to `println!`).
- `app.rs` composes the layers via trait bounds / trait objects.
- `main.rs` performs concrete wiring (`UreqHttpClient`, `FsCacheStore`, `SystemClock`) and translates `Result<(), PrayError>` to `std::process::ExitCode`.

---

## 3. Core Traits & Dependency Injection Seams

All I/O boundaries are expressed as small, idiomatic Rust traits using borrowing and typed `Result<T, PrayError>`:

```rust
use std::collections::BTreeMap;
use std::time::SystemTime;

use chrono::NaiveDate;

use crate::domain::location::{Coordinates, Location};
use crate::domain::options::{CalculationMethod, JuristicSchool};
use crate::domain::prayer::PrayerSchedule;
use crate::error::PrayError;

/// Minimal synchronous HTTP transport seam.
/// Implementations must redact sensitive query params (such as `api_key`)
/// before formatting any error message.
pub trait HttpClient {
    fn get_json(&self, url: &str, query: &[(&str, &str)]) -> Result<String, PrayError>;
}

/// Upstream prayer-times provider seam.
pub trait PrayerProvider {
    fn fetch_schedule(
        &self,
        coords: Coordinates,
        date: NaiveDate,
        method: CalculationMethod,
        school: JuristicSchool,
    ) -> Result<PrayerSchedule, PrayError>;
}

/// Forward geocoder resolving (city, country) into coordinates.
pub trait Geocoder {
    fn geocode(&self, city: &str, country: &str) -> Result<Location, PrayError>;
}

/// Keyless IP geolocation lookup.
pub trait IpLocator {
    fn detect(&self) -> Result<Location, PrayError>;
}

/// Namespaced local cache storage with TTL awareness.
pub trait CacheStore {
    fn get<T: serde::de::DeserializeOwned>(&self, key: &str, now_secs: u64) -> Option<T>;
    fn put<T: serde::Serialize>(&self, key: &str, value: &T, ttl_secs: u64, now_secs: u64) -> Result<(), PrayError>;
    fn status(&self) -> Result<CacheStatus, PrayError>;
    fn clear(&self) -> Result<u64, PrayError>;
}

/// Wall-clock seam enabling deterministic countdown and cache-TTL tests.
pub trait Clock {
    fn now(&self) -> SystemTime;
    fn unix_secs(&self) -> u64 {
        self.now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }
}

#[derive(Debug, Default)]
pub struct CacheStatus {
    pub path: std::path::PathBuf,
    pub total_bytes: u64,
    pub entries_by_namespace: BTreeMap<String, usize>,
}
```

### Why This Design Works Well

- **Zero mock-server boilerplate for unit tests:** `FakeHttpClient` returns fixture JSON from memory; `FixedClock` pins timestamps for countdown and TTL edge cases; `MemoryCache` or `tempfile::TempDir` exercises caching without touching `~/.cache/pray`.
- **Easy provider swaps:** Changing Open-Meteo to Nominatim or `ipwho.is` to another IP API requires writing one new struct implementing `Geocoder` or `IpLocator`.

---

## 4. Domain Model & Wire DTO Separation

### 4.1 Core Domain Types (`src/domain/`)

```rust
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Coordinates {
    lat: f64,
    lon: f64,
}

impl Coordinates {
    /// Constructs validated coordinates (`lat` in `-90..=90`, `lon` in `-180..=180`).
    pub fn new(lat: f64, lon: f64) -> Result<Self, PrayError> {
        if !lat.is_finite() || !(-90.0..=90.0).contains(&lat) {
            return Err(PrayError::Validation(format!("latitude {lat} out of range -90..=90")));
        }
        if !lon.is_finite() || !(-180.0..=180.0).contains(&lon) {
            return Err(PrayError::Validation(format!("longitude {lon} out of range -180..=180")));
        }
        Ok(Self { lat, lon })
    }

    pub fn lat(&self) -> f64 { self.lat }
    pub fn lon(&self) -> f64 { self.lon }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Location {
    pub coords: Coordinates,
    pub label: String,
    pub timezone: Option<String>,
    pub source: LocationSource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LocationSource {
    ExplicitCoords,
    Geocoded,
    ConfigCoords,
    IpAuto,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrayerSchedule {
    pub date: DateInfo,
    pub timezone: String,
    pub times: PrayerTimes,
    pub prohibited_times: Option<ProhibitedTimes>,
    pub method_label: String,
    pub school: JuristicSchool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrayerTimes {
    pub fajr: String,      // Canonical "HH:MM"
    pub sunrise: String,
    pub dhuhr: String,
    pub asr: String,
    pub maghrib: String,
    pub isha: String,
    pub imsak: Option<String>,
    pub sunset: Option<String>,
    pub midnight: Option<String>,
    pub first_third: Option<String>,
    pub last_third: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProhibitedTimes {
    pub sunrise: Option<TimeInterval>,
    pub zawal: Option<TimeInterval>,
    pub sunset: Option<TimeInterval>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeInterval {
    pub start: String,
    pub end: String,
}
```

### 4.2 Anti-Corruption Layer (`src/api/dto.rs`)

> **Wire Schema Verification:** Because the full interactive documentation at `https://islamicapi.com/doc/` requires an authenticated developer account, **verify the live JSON payload and query parameter names** (`lon` vs `lng`, `school` values, `date` format, `times` vs `timings`, `prohibited_times`, and `date.hijri`) before locking down `src/api/dto.rs`. Store sanitized sample JSON payloads in `tests/fixtures/` so DTO parsing is verified offline on every `cargo test`.

`api/dto.rs` deserializes raw upstream JSON into private/internal `#[derive(Deserialize)]` structs and converts them via `TryFrom<PrayerResponseDto> for PrayerSchedule`. That conversion:

- Validates required prayer fields (`fajr`, `sunrise`, `dhuhr`, `asr`, `maghrib`, `isha`).
- Normalizes time strings (stripping trailing timezone suffixes like ` (BST)` if present) into canonical `HH:MM`.
- Extracts Hijri and Gregorian dates cleanly.
- Leaves optional auxiliary/prohibited fields as `Option<...>` so minor upstream variations never crash default rendering.

---

## 5. Key Subsystems Deep Dive

### 5.1 Configuration Layering (`src/config.rs`)

Configuration uses a two-stage model:

1. **`PartialConfig`** — every field is `Option<T>`, deserialized separately from:
   - `config.toml` (missing file yields `PartialConfig::default()`),
   - environment variables (`ISLAMICAPI_KEY`, `PRAY_METHOD`, `PRAY_SCHOOL`, `PRAY_TIME_FORMAT`, `PRAY_ICONS`, `NO_COLOR`, `CLICOLOR_FORCE`),
   - CLI flags (`cli.rs`).
2. **Merge & Validate** — `merge_configs(cli, env, file)` resolves each field via `.or(...)` in strict precedence order (`CLI > Env > Config > Defaults`) and produces a validated `ResolvedConfig` along with provenance metadata (`ConfigSource::{Cli, Env, File, Default}`) used by `pray config show`.

`save_config` writes atomically (temp file in parent dir + rename) and calls `std::fs::Permissions::from_mode(0o600)` on Unix (`#[cfg(unix)]`).

### 5.2 Location Pipeline (`src/location/mod.rs`)

`LocationResolver::resolve` implements the exact 5-step precedence defined in [spec.md §5](spec.md#5-location-resolution-specification):

1. Explicit `--lat`/`--lon` → immediate `Location` (no network call).
2. Explicit `--city`/`--country` → check `geo/{country}_{city}.json` cache (TTL 30 days) → call `Geocoder::geocode` → write cache.
3. `--auto` → check `ip/current.json` cache (TTL 30 minutes) → call `IpLocator::detect` → write cache.
4. Config `[location]`:
   - If both `lat` and `lon` are set → immediate `Location`.
   - Else if both `city` and `country` are set → same cached `Geocoder` path as step 2.
   - Else if partially populated → return `PrayError::Config`.
5. Fallback → same cached `IpLocator` path as step 3.

Cache keys for geocoding sanitize both `country` and `city` to lowercase ASCII alphanumeric segments joined by `-`, preventing path traversal or weird filesystem characters.

### 5.3 Caching Engine (`src/cache.rs`)

`FsCacheStore` stores entries under `$XDG_CACHE_HOME/pray/` (`directories::ProjectDirs::from("", "", "pray").cache_dir()`):

```rust
#[derive(Debug, Serialize, Deserialize)]
struct CacheEnvelope<T> {
    schema_version: u32, // Currently 1
    fetched_at: u64,     // Unix seconds
    ttl_secs: u64,
    data: T,
}
```

- **Read path:** Read file → parse `CacheEnvelope<T>` → verify `schema_version == 1` → verify `now_secs.saturating_sub(fetched_at) < ttl_secs`. Any I/O error, parse error, version mismatch, or expiry returns `None` (cache miss).
- **Write path:** Ensure parent directory exists → serialize JSON → write to sibling temp file (`.tmp.<pid>.<name>`) → `rename` into place. Write errors are non-fatal for the main command (logged softly if needed).
- **Opportunistic eviction:** When storing a new `prayer/` entry, delete files inside `prayer/` whose modification time (or `fetched_at`) is older than 7 days (`604_800s`).
- **Prayer cache key:** `prayer/{lat:.4}_{lon:.4}_{date}_{method}_{school}.json`. Rounding to 4 decimal places (~11 m) avoids cache misses from minor IP-geolocation jitter.
- **`--no-cache`:** `PrayerService` and `LocationResolver` skip `cache.get(...)`, call upstream providers, and still call `cache.put(...)` on success so subsequent normal runs are warm.

### 5.4 Next-Prayer & Timezone Engine (`src/domain/schedule.rs`)

Computing the next obligatory prayer accurately requires timezone awareness:

1. Parse `schedule.timezone` into `chrono_tz::Tz`. (If the API omits or returns an unknown IANA string, fall back gracefully to `location.timezone` if known, or disable countdown with a clear warning.)
2. Convert `clock.now()` to `DateTime<Tz>` to determine `local_today` and `local_now`.
3. If `requested_date != local_today`, return `None` (no highlight / no countdown).
4. Evaluate the 5 obligatory prayers (`Fajr`, `Dhuhr`, `Asr`, `Maghrib`, `Isha`) in order:
   - Parse `HH:MM` into `NaiveTime`.
   - Combine with `local_today` via `tz.from_local_datetime(&naive_dt)`.
   - **DST edge cases:**
     - `LocalResult::Single(dt)` → use `dt`.
     - `LocalResult::Ambiguous(earliest, _)` → choose `earliest` (first occurrence during fall-back).
     - `LocalResult::None` (spring-forward gap) → advance to the next valid instant or skip safely without panicking.
   - Return the first obligatory prayer where `prayer_dt > local_now`.
5. **Post-Isha wrap-around:** If all 5 prayers for `local_today` are `<= local_now`, `app.rs` requests tomorrow's schedule (`local_today + 1 day`, hitting cache when available).
   - On success: compute countdown to tomorrow's `Fajr` and mark `is_tomorrow = true`.
   - On failure (e.g., offline): return a `NextPrayerInfo::TomorrowUnavailable` variant so today's schedule still renders cleanly.

### 5.5 Rendering Pipeline (`src/render/`)

```rust
pub struct RenderOptions {
    pub use_color: bool,
    pub icon_mode: EffectiveIconMode, // Nerd | Emoji | Ascii | None
    pub time_format: TimeFormat,      // H24 | H12
    pub show_all: bool,
}
```

- **Color resolution (`theme.rs`):** Follows `spec.md §7.6` (`--color` flag > `NO_COLOR` > `CLICOLOR_FORCE` > `std::io::stdout().is_terminal()`). Styles are applied conditionally via `owo-colors` (`if_supports_color` or explicit `use_color` helper) so zero ANSI escape sequences are emitted when disabled.
- **Icon resolution (`icons.rs`):** Maps `IconMode::Auto` to the configured style (default `Nerd`) on interactive TTYs and degrades to `Ascii` on non-TTYs.
- **Column alignment:** Pads prayer labels and icons using `unicode_width::UnicodeWidthStr::width` rather than `.len()` or `.chars().count()` so multi-byte Nerd Font glyphs and wide emojis line up cleanly.
- **No direct stdout printing:** `render_schedule(writer: &mut impl Write, view: &ScheduleView, opts: &RenderOptions) -> Result<(), PrayError>` makes snapshot testing trivial with `Vec<u8>`.

---

## 6. Error Handling Architecture (`src/error.rs`)

Library code uses a single typed `thiserror` enum:

```rust
use std::process::ExitCode;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PrayError {
    #[error("{0}")]
    Validation(String),

    #[error("configuration error: {0}")]
    Config(String),

    #[error("authentication error: {0}")]
    Auth(String),

    #[error("location error: {0}")]
    Location(String),

    #[error("network error: {0}")]
    Network(String),

    #[error("API error (HTTP {status}): {message}")]
    Api { status: u16, message: String },

    #[error("failed to parse upstream response: {0}")]
    Parse(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

impl PrayError {
    pub fn exit_code(&self) -> ExitCode {
        match self {
            Self::Validation(_) => ExitCode::from(2),
            Self::Config(_) | Self::Auth(_) => ExitCode::from(3),
            Self::Location(_) => ExitCode::from(4),
            Self::Network(_) | Self::Api { .. } | Self::Parse(_) | Self::Io(_) => ExitCode::from(1),
        }
    }
}
```

### Secret Redaction

`UreqHttpClient` constructs URLs internally and passes query params via `ureq`'s query builder. Any error coming back from `ureq` is scrubbed via a `redact_url_secrets(&str)` helper (replacing `api_key=<value>` with `api_key=REDACTED`) **before** constructing `PrayError::Network` or `PrayError::Api`. Raw `api_key` values are also never stored in `Debug` outputs (wrapped in a `SecretString` newtype whose `fmt::Debug` prints `"SecretString(***)"`).

---

## 7. Crate Dependency Plan

| Crate | Purpose | Key Features / Notes |
|---|---|---|
| `clap` | CLI parsing & validation | `derive` |
| `ureq` | Synchronous HTTPS client | `rustls` (default TLS, no OpenSSL), `json` |
| `serde` | Serialization framework | `derive` |
| `serde_json` | JSON DTOs & cache envelope | default |
| `toml` | `config.toml` read/write | default |
| `directories` | Cross-platform XDG config/cache paths | default |
| `chrono` | Date/time parsing & arithmetic | `serde` (or minimal `clock`, `std`) |
| `chrono-tz` | IANA timezone database | accurate countdowns across timezones & DST |
| `owo-colors` | Terminal ANSI colors | lightweight, zero-alloc styling |
| `unicode-width` | Display-column width calculation | aligns Nerd Font & emoji columns accurately |
| `thiserror` | Typed error enums | minimal macro crate |
| `assert_cmd` *(dev)* | CLI integration tests | binary exit codes & stdout/stderr assertions |
| `predicates` *(dev)* | Assertions for `assert_cmd` | dev-dependency only |
| `tempfile` *(dev)* | Isolated temp config/cache dirs | dev-dependency only |

*(Optional for `pray init` UX during implementation: plain `std::io::stdin` prompts keep dependencies minimal; `dialoguer` or `rpassword` can be added only if masked interactive typing is desired.)*

---

## 8. Extensibility for Future IslamicAPI v1 Endpoints

Adding a future endpoint (e.g., `pray ramadan`, `pray qibla`, `pray zakat`, or `pray names`) requires no changes to config merging, HTTP transport, secret redaction, location resolution, or cache infrastructure:

1. Add a new `Commands` variant in `src/cli.rs`.
2. Add a new domain struct in `src/domain/<feature>.rs`.
3. Add a wire DTO + `TryFrom` and a method on `PrayerProvider` (or a new focused trait, e.g., `QiblaProvider`) in `src/api/`.
4. Add a new namespace prefix in `FsCacheStore` (e.g., `qibla/`, `ramadan/`).
5. Add a renderer function in `src/render/<feature>.rs` reusing `IconSet` and `Theme`.
6. Wire it in `src/app.rs`.

Future `--json` output mode can similarly serialize canonical `domain::*` structs directly via `serde_json::to_writer` without altering API or cache layers.

---

## 9. Architecture Decision Records (ADRs)

### ADR-001: Synchronous `ureq` + `rustls` over `tokio` + `reqwest`
- **Context:** `pray` is a single-shot CLI making 1–3 small HTTPS calls (0 on cache hit).
- **Decision:** Use `ureq` with `rustls` and no async runtime.
- **Consequences:** Faster compile times, smaller binary, instant cold startup, simpler trait signatures, zero OpenSSL system dependencies. If a future daemon/watch mode needs high concurrency, it can be introduced behind the `HttpClient` trait.

### ADR-002: Client-Side Geocoding (Open-Meteo) & Keyless IP Geolocation Behind Traits
- **Context:** `islamicapi.com` requires `lat` and `lon`, while users want optional `[city, country]` and automatic IP detection.
- **Decision:** Use Open-Meteo Geocoding API and `ipwho.is` behind `Geocoder` and `IpLocator` traits, both aggressively cached.
- **Consequences:** Zero extra API keys required for users; providers can be swapped cleanly if rate limits or terms change; privacy impact is explicit and avoidable via fixed config/CLI location.

### ADR-003: `chrono` + `chrono-tz` for Timezone-Accurate Countdowns
- **Context:** Next-prayer countdowns must be accurate in the *target location's* IANA timezone (including DST transitions), not only the host machine's timezone.
- **Decision:** Use `chrono` with `chrono-tz`.
- **Consequences:** Mature ecosystem, straightforward `serde` support, handles DST `Ambiguous`/`None` cases explicitly via `LocalResult`. *(Alternative considered: `jiff`, which is excellent and modern, but `chrono` + `chrono-tz` matches well with `serde` and widespread Rust 2021 examples.)*

### ADR-004: File-Based XDG JSON Cache with Atomic Writes (vs. SQLite)
- **Context:** Cache holds a small number of small JSON documents (typically `< 50` files).
- **Decision:** Store versioned JSON envelopes as individual files in `$XDG_CACHE_HOME/pray/` using temp-file + atomic rename writes.
- **Consequences:** No C/SQLite build dependency, trivial inspection (`pray cache status`, `ls`, `cat`), self-healing on corruption, simple TTL/eviction logic.

### ADR-005: Anti-Corruption DTO Layer over Direct Serde Reuse
- **Context:** Full `islamicapi.com` wire schema must be verified against an authenticated response and may evolve independently of CLI UX.
- **Decision:** Isolate wire structs in `src/api/dto.rs` and translate into canonical `src/domain/` structs via `TryFrom`.
- **Consequences:** Domain, cache, countdown, and rendering code remain stable even if upstream JSON keys change.

---

## 10. Testing & Quality Strategy

### Unit Tests (colocated `#[cfg(test)] mod tests`)
- **Domain & schedule math:** coordinate validation, 24h/12h formatting, next-prayer selection, exact-minute boundary, post-Isha wrap-around, non-today suppression, DST ambiguous/gap handling using `FixedClock`.
- **Config merging:** full precedence matrix (`CLI > Env > File > Default`), partial `[location]` rejection, `SecretString` redaction, `api.key` masking.
- **Cache store:** TTL hit/miss, `schema_version` mismatch recovery, corrupted JSON recovery, opportunistic 7-day eviction, atomic overwrite.
- **API DTO mapping:** fixture JSON parsing, missing optional auxiliary/prohibited fields, malformed required fields, secret redaction in error strings.
- **Renderer:** deterministic output tests written to `Vec<u8>` covering `nerd`, `emoji`, `ascii`, `none`, `--all`, `--12h`, and color enabled/disabled.

### Integration Tests (`tests/`)
- `tests/cli_validation.rs`: exercises the compiled `pray` binary via `assert_cmd` for flag mutual exclusions, invalid coordinates/dates, unknown config keys, and exact exit codes (`2`, `3`).
- `tests/prayer_flow.rs`: exercises `app.rs` end-to-end with `FakeHttpClient`, `FixedClock`, and `TempDir` cache across cache-miss, cache-hit, `--no-cache`, `--auto`, geocoding, and post-Isha wrap-around.
- `tests/render_output.rs`: verifies non-TTY auto-degradation (`ascii`, no ANSI codes) and `NO_COLOR` / `CLICOLOR_FORCE` behavior.

### Required Validation Commands

```bash
cargo fmt --check
cargo clippy --all-targets --all-features
cargo test
cargo test --doc
```
