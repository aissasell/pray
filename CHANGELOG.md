# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.3] - 2026-12-26

### Changed

- **US location display** (`src/domain/location.rs`, `src/location/ip.rs`, `src/location/geocoder.rs`): Locations in the United States now omit `United States` and display the state instead (e.g., `Gadsden, Alabama`, `Austin, Texas`) across both IP auto-detection and city/country geocoding.

### Added

- **CI release auto-retry** (`.github/workflows/retry-release.yml`): Added a scheduled `ubuntu-latest` workflow (every 30 minutes + manual dispatch) that automatically retries failed `Release` workflow runs within 72 hours (handling transient GitHub hosted macOS arm64 runner capacity timeouts).

## [0.1.2] - 2026-12-23

### Added

- **Multi-distro packaging & release automation** (`dist-workspace.toml`, `.github/workflows/release.yml`, `.github/workflows/packages.yml`, `.github/workflows/copr.yml`, `pray.spec`, `.copr/Makefile`, `packaging/nfpm.yaml`, `packaging/update-release-notes.py`, `packaging/arch/PKGBUILD`): Added `cargo-dist` cross-platform release builds, Linux `.deb`/`.rpm`/`.pkg.tar.zst` packaging, GitHub Pages APT (`aissasell/apt`) and Pacman (`aissasell/arch`) publishing, and Fedora Copr (`aissasell/pray`) builds.
- **Smart installer** (`docs/public/install.sh`): Added Linux/macOS installer with automatic Copr/APT/Pacman repository setup and standalone fallback.
- **License & Cargo metadata** (`LICENSE`, `Cargo.toml`): Added MIT license and `repository` / `[profile.dist]` configuration.
- **Nerd Font webfont in docs** (`docs/astro.config.mjs`, `docs/src/styles/custom.css`): Added `Symbols Nerd Font Mono` via CDN so Nerd Font icons render inside code blocks and inline code.

### Fixed

- **Docs landing page flags** (`docs/src/content/docs/index.mdx`): Prevented Smartypants from converting `--` into en-dashes inside `<Card>` components.

## [0.1.1] - 2026-12-23

### Added

- **Shell prompt & status-bar `--oneline` mode** (`src/cli.rs`, `src/http.rs`, `src/render/oneline.rs`, `src/app.rs`, `src/main.rs`): Single-line output for Starship, tmux, and Waybar with automatic `300 ms` total HTTP timeout (`ONELINE_TIMEOUT`), clean stale-cache fallback without offline footer, post-Isha wrap-around to tomorrow's `Fajr`, and silent empty output on unrecoverable failures.
- **Astro Starlight documentation site & branding** (`docs/`, `.github/workflows/deploy.yml`): Added guides and reference pages, Islamic geometric Rub el Hizb and crescent SVG logo and favicon (`docs/src/assets/logo.svg`, `docs/public/favicon.svg`), emerald-and-gold Starlight theme (`docs/src/styles/custom.css`), and GitHub Pages deployment workflow.

### Changed

- **Documentation** (`README.md`): Updated with `--oneline` usage, Starship integration, direct IslamicAPI key dashboard link, and links to the Starlight documentation site and `CHANGELOG.md`.

## [0.1.0] - 2026-12-21

### Added

- **Core `pray` CLI** (`src/`): Synchronous Rust 2021 binary (`ureq` + `rustls`, `#![forbid(unsafe_code)]`, zero `unwrap()` in production code) fetching daily schedules from `https://islamicapi.com/api/v1/prayer-time/`.
- **Daily & extended schedules** (`--all`, `--12h`/`--24h`, `--tomorrow`, `--date`): Displays the 5 obligatory prayers plus dimmed `Sunrise (non-obligatory)`, Gregorian and Hijri dates, timezone-aware (`chrono-tz`) next-prayer countdowns with DST safety and post-Isha wrap-around to tomorrow's `Fajr`, plus optional auxiliary and prohibited prayer windows.
- **5-step location resolution** (`src/location/`): Supports `--lat`/`--lon`, `--city`/`--country` (via Open-Meteo geocoding with country alias matching), `--auto`, saved `config.toml` defaults, and automatic IP geolocation fallback (`ipwho.is`).
- **Layered config & subcommands** (`pray init`, `pray config`, `pray cache`): Strict `CLI > Env > config.toml > Defaults` precedence, atomic `0600` Unix config writes, masked `api.key` display (`--reveal` to unmask), and `SecretString` redaction across errors.
- **Icons, colors & TTY degradation** (`src/render/`): `--icons auto|nerd|emoji|ascii|none`, `--color auto|always|never`, `NO_COLOR`, `CLICOLOR_FORCE`, `unicode-width` column alignment, and automatic plain degradation when piped.
- **Versioned XDG cache with offline fallback** (`src/cache.rs`): `CacheLookup::{Fresh, Stale, Miss}` across `prayer` (24h TTL, 7d eviction), `geo` (30d TTL), and `ip` (30m TTL), atomic writes, and automatic stale fallback on transient network/API failures (`--no-cache` enforces live fetch).

[unreleased]: https://github.com/aissasell/pray/compare/0.1.3...HEAD
[0.1.3]: https://github.com/aissasell/pray/compare/0.1.2...0.1.3
[0.1.2]: https://github.com/aissasell/pray/compare/0.1.1...0.1.2
[0.1.1]: https://github.com/aissasell/pray/compare/0.1.0...0.1.1
[0.1.0]: https://github.com/aissasell/pray/releases/tag/0.1.0
