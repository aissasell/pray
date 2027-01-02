# `pray` — Software Architecture

> **Status:** Updated for offline-first architecture
> **Edition / Runtime:** Rust 2021 · Synchronous (`ureq` + `rustls`, no Tokio)
> **Related docs:** [spec.md](spec.md) · [README.md](README.md)

---

## 1. High-Level Architecture & Data Flow

`pray` is structured as a **library crate (`src/lib.rs`) + thin binary entrypoint (`src/main.rs`)** with `#![forbid(unsafe_code)]`. All prayer-time calculations happen locally in pure Rust (`src/calc/`), while optional network lookups (`ipwho.is` and Open-Meteo) sit behind narrow traits with XDG caching and stale-cache fallback.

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
        D --> L2["CLI --city/--country -> OpenMeteoGeocoder"]
        D --> L3["CLI --auto -> IpWhoIsLocator"]
        D --> L4["Config Default (coords or city/country)"]
        D --> L5["Fallback -> IpWhoIsLocator"]
    end

    L2 <--> CACHE["XDG JSON CacheStore (tz / geo / ip)"]
    L3 <--> CACHE
    L4 <--> CACHE
    L5 <--> CACHE

    LOC --> TZ["Timezone Resolver"]
    TZ --> T1["--tz / PRAY_TZ / location.timezone"]
    TZ --> T2["Location metadata (geo / ip)"]
    TZ --> T3["OpenMeteoTimezoneLookup (cached 30d)"]
    TZ --> T4["SystemTimezone (iana-time-zone) / UTC"]
    T3 <--> CACHE

    TZ --> CALC["Local Astronomical Engine (src/calc/)"]
    CALC --> SCHED["Schedule Analyzer (chrono-tz, next prayer, post-Isha wrap-around)"]
    SCHED --> R["Terminal Renderer (IconSet, owo-colors, unicode-width, TTY)"]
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
│   ├── lib.rs                # #![forbid(unsafe_code)], public module exports
│   ├── app.rs                # Top-level orchestration (run_prayer, init, config, cache)
│   ├── cli.rs                # clap v4 derive structs, enums, mutual exclusion & validation
│   ├── config.rs             # ConfigFile, EnvConfig, ResolvedConfig, TOML load/save (0600)
│   ├── error.rs              # PrayError (thiserror), ExitCode mapping
│   ├── hijri.rs              # HijriCalendarLookup, AladhanHijriLookup, HijriResolver (30d cache)
│   ├── cache.rs              # CacheStore trait, FsCacheStore, CacheEnvelope<T>, atomic writes
│   ├── http.rs               # HttpClient trait, UreqHttpClient (rustls, timeouts)
│   ├── clock.rs              # Clock trait & SystemClock
│   ├── domain/
│   │   ├── mod.rs
│   │   ├── location.rs       # Coordinates, Location, LocationSource, US state label formatter
│   │   ├── prayer.rs         # PrayerSchedule, PrayerTimes, ProhibitedTimes, DateInfo, HijriDate
│   │   ├── options.rs        # CalculationMethod (23), JuristicSchool, HighLatitudeRule, PrayerTune
│   │   └── schedule.rs       # NextPrayerInfo, DST-safe countdown math, ScheduleView
│   ├── calc/
│   │   ├── mod.rs            # calculate_schedule, CalcOptions, high-lat & derived/prohibited times
│   │   ├── solar.rs          # Julian Day, USNO/Meeus declination/EoT, transit, hour angle, Asr
│   │   ├── methods.rs        # MethodParams for all 23 calculation methods
│   │   └── hijri.rs          # Tabular/Kuwaiti Gregorian -> Hijri conversion with day shift
│   ├── location/
│   │   ├── mod.rs            # LocationResolver (5-step precedence pipeline)
│   │   ├── geocoder.rs       # Geocoder trait & OpenMeteoGeocoder
│   │   ├── ip.rs             # IpLocator trait & IpWhoIsLocator
│   │   └── timezone.rs       # TimezoneLookup, OpenMeteoTimezoneLookup, SystemTimezone, TimezoneResolver
│   └── render/
│       ├── mod.rs            # render_schedule writing to impl std::io::Write
│       ├── oneline.rs        # render_oneline single-line prompt output
│       ├── icons.rs          # IconSet lookup for nerd / emoji / ascii / none
│       └── theme.rs          # owo-colors styling & NO_COLOR / CLICOLOR_FORCE / TTY resolution
└── tests/
    ├── cli_validation.rs     # Binary CLI validation, config round-trip, exit codes (assert_cmd)
    ├── prayer_flow.rs        # End-to-end tests with FakeHttp, FixedClock, StubSysTz, TempDir cache
    └── render_output.rs      # Offline TTY/pipe/color/icon rendering verification
```

### Dependency Rules

- `domain/` has **zero** dependencies on `http`, `calc`, `cache`, `cli`, `config`, or `render`.
- `calc/` is pure computation depending only on `domain`, `chrono`, and `chrono-tz` — zero network, filesystem, or terminal access.
- `location/{geocoder,ip,timezone}.rs` encapsulate all external HTTP adapters (`ipwho.is` and Open-Meteo).
- `render/` writes strictly to `impl std::io::Write`.
- `main.rs` wires `UreqHttpClient`, `FsCacheStore`, `SystemClock`, and `IanaSystemTimezone`.

---

## 3. Core Traits & Seams

- `HttpClient`: synchronous GET returning JSON string (`UreqHttpClient` uses `5s`/`10s` default timeouts, or `300ms` total in `--oneline` mode).
- `Geocoder`: forward `(city, country)` lookup via Open-Meteo.
- `IpLocator`: keyless IP lookup via `ipwho.is`.
- `TimezoneLookup`: coordinate-to-IANA timezone lookup via Open-Meteo forecast endpoint.
- `HijriCalendarLookup`: fetches a full Gregorian month's Hijri dates from AlAdhan's `gToHCalendar/{month}/{year}` endpoint (cached 30 days under `hijri/`); falls back to stale cache or local tabular Hijri + `hijri_shift` when offline. Skipped on `--hijri-source local`, CLI `--hijri-shift`, and `--oneline`.
- `CacheStore`: schema-versioned XDG JSON cache with `CacheLookup::{Fresh, Stale, Miss}`.
- `Clock`: injectable wall clock for deterministic countdowns and TTL tests.

---

## 4. Key Architectural Decisions

- **Pure-Rust calculation engine over external API:** Eliminates API key setup, network latency, rate limits, and third-party availability risks while keeping full transparency over all 23 methods, high-latitude fallbacks, prohibited windows, and Hijri conversion.
- **Zero new astronomy crates:** Only `iana-time-zone = "0.1"` (already a transitive dependency of `chrono` in `Cargo.lock`) was added as a direct dependency for cross-platform host timezone fallback.
- **UTC solar math with wrapped Date Line transit delta:** Computes solar transit relative to `local_noon` in the target `chrono_tz::Tz`, keeping DST transition days and extreme-offset timezones (`Pacific/Kiritimati`, UTC+14) accurate.
- **Open-Meteo for both geocoding and coordinate timezone lookup:** Reuses one keyless provider for both missing location metadata paths while `ipwho.is` handles optional IP auto-detection.
- **Backward-compatible `ConfigFile`:** Does not set `#[serde(deny_unknown_fields)]`, so existing users with legacy `[api]` sections in `config.toml` keep working seamlessly.
- **Stale-while-offline caching:** Retained for `tz/`, `geo/`, and `ip/` namespaces so even network-backed location/timezone lookups degrade gracefully when offline.

---

## 5. Testing & Quality Strategy

- **Astronomical regression tests (`src/calc/`):** Verified within `<= 1 minute` against real IslamicAPI fixtures (`2026-12-20` MWL+Shafi and `2026-12-22` ISNA+Hanafi), plus all 23 methods ordered, Makkah Ramadan `+120m`, high-latitude summer solstice (`Oslo`, `Reykjavik`), DST spring-forward/fall-back, `Pacific/Kiritimati`, `PrayerTune`, and `hijri_shift` rollover.
- **Timezone resolver tests (`src/location/timezone.rs`):** Override precedence, location reuse, cache hit, stale fallback, system-TZ fallback, UTC fallback, invalid JSON rejection.
- **CLI & integration tests (`tests/`):** Offline zero-HTTP execution, legacy `[api]` compatibility, negative CLI/config values (`--lon`, `--hijri-shift`, `tune.fajr`), `ipwho.is` single-call flow, Open-Meteo geocoding & timezone flows, post-Isha wrap-around, `--oneline` behavior, and color/icon degradation.

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo test --doc
```
