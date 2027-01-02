# pray

A fast, offline-first Rust CLI tool that calculates daily Islamic prayer times locally with zero API keys required, and displays them cleanly in your terminal with optional colors and Nerd Font icons.

> **Documentation:** [aissasell.github.io/pray](https://aissasell.github.io/pray/) · [CHANGELOG.md](CHANGELOG.md)

## Features

- **Offline-first astronomical calculation** — computes the 5 obligatory prayers (`Fajr`, `Dhuhr`, `Asr`, `Maghrib`, `Isha`), `Sunrise`, auxiliary times, and prohibited windows locally in pure Rust with **no API key required**.
- **AlAdhan Hijri calendar adjustments (with offline backup)** — fetches the monthly Hijri calendar from AlAdhan (`gToHCalendar`, cached for 30 days under `hijri/`), with automatic fallback to local tabular Hijri + `defaults.hijri_shift` when offline, or opt out via `--hijri-source local`.
- **23 calculation methods & customization** — supports MWL, ISNA, Makkah (with Ramadan `+120m`), Egypt, Karachi, Jafari, Tehran, and more, plus high-latitude rules (`--high-lat`), Hijri date shifts (`--hijri-shift`), and per-prayer minute tuning (`[tune]`).
- **Next-prayer highlight & countdown** — timezone-aware (`chrono-tz`) countdown with automatic, offline post-Isha wrap-around to tomorrow's `Fajr`.
- **Extended view (`--all`)** — optionally displays auxiliary times (`Imsak`, `Sunset`, `Midnight`, `First Third`, `Last Third`) and **prohibited prayer times** (`Sunrise`, `Zawal`, `Sunset` windows).
- **Flexible location & timezone resolution**:
  1. Explicit coordinates (`--lat` / `--lon`) — optionally paired with `--tz <IANA>` for 100% offline execution; otherwise resolves timezone via Open-Meteo (cached 30 days) with host system timezone fallback.
  2. Explicit city & country (`--city` / `--country`, geocoded via Open-Meteo with timezone included).
  3. Forced IP auto-detection (`--auto` via `ipwho.is` with timezone included).
  4. Saved default in `~/.config/pray/config.toml`.
  5. Automatic IP geolocation fallback (`ipwho.is`).
- **Colors & Nerd Font icons with graceful fallbacks** — `--icons auto|nerd|emoji|ascii|none`, `--color auto|always|never`, full `NO_COLOR` / `CLICOLOR_FORCE` support, and automatic plain degradation when piped.
- **Date navigation** — view `--tomorrow` or any `--date YYYY-MM-DD`.
- **Fast & lightweight** — synchronous Rust binary (`ureq` + `rustls`, no Tokio runtime) with local XDG disk caching (`hijri` 30d, `tz` 30d, `geo` 30d, `ip` 30m) and automatic offline stale-cache fallback.
- **Shell prompt & status-bar mode (`--oneline`)** — single-line output for Starship, tmux, and Waybar with instant local calculation, `300 ms` HTTP timeout cap for cold IP/TZ lookups, clean stale fallback without offline footer, and silent empty output on unrecoverable failures.

## Sample Output

Interactive terminal (default 24-hour format, Nerd Font icons):

```text
  󰍎 London, United Kingdom
  󰃭 Sun, 20 Dec 2026  ·  11 Rajab 1448 AH
  󰒓 MWL · Shafi · Europe/London (GMT)

  ──────────────────────────────────────────────
  󰖜  Fajr        06:12
  󰖚  Sunrise     08:03   (non-obligatory)
  󰖙  Dhuhr       12:00
  󰖕  Asr         13:41   ◀ next (in 1h 24m)
  󰖛  Maghrib     15:54
  󰖔  Isha        17:44
  ──────────────────────────────────────────────
```

ASCII fallback (`--icons ascii` or piped output):

```text
  Location : London, United Kingdom
  Date     : Sun, 20 Dec 2026  |  11 Rajab 1448 AH
  Settings : MWL | Shafi | Europe/London (GMT)

  ----------------------------------------------
  [F] Fajr        06:12
  [R] Sunrise     08:03   (non-obligatory)
  [D] Dhuhr       12:00
  [A] Asr         13:41   <-- next (in 1h 24m)
  [M] Maghrib     15:54
  [I] Isha        17:44
  ----------------------------------------------
```

## Prerequisites

- **No API key required!**
- **Rust toolchain (optional):** Rust 2021 edition if building from source (install via [rustup](https://rustup.rs)).
- **Nerd Font (optional):** For crisp icons in `nerd` mode, use a patched font such as [JetBrainsMono Nerd Font](https://www.nerdfonts.com) or FiraCode Nerd Font. Without one, pass `--icons emoji`, `--icons ascii`, or `--icons none`.

## Installation

### Linux & macOS (Recommended)

```sh
curl -fsSL https://aissasell.github.io/pray/install.sh | sh
```

On Fedora, Debian/Ubuntu, and Arch Linux, this configures the native Copr (`dnf`), APT (`apt`), or Pacman (`pacman`) repository automatically. Elsewhere (or with `--standalone`), it installs the prebuilt binary into `~/.local/bin`.

### Debian & Ubuntu (APT)

```bash
sudo install -d -m 0755 /etc/apt/keyrings
sudo curl -fsSL https://aissasell.github.io/apt/pubkey.gpg -o /etc/apt/keyrings/aissasell.asc && sudo chmod 0644 /etc/apt/keyrings/aissasell.asc
echo "deb [signed-by=/etc/apt/keyrings/aissasell.asc] https://aissasell.github.io/apt stable main" | sudo tee /etc/apt/sources.list.d/aissasell.list
sudo apt update && sudo apt install pray
```

### Fedora (Copr)

```bash
sudo dnf copr enable aissasell/pray
sudo dnf install pray
```

### Arch Linux (Pacman)

```bash
curl -fsSL https://aissasell.github.io/arch/pubkey.gpg | sudo pacman-key --add -
sudo pacman-key --lsign-key aissasell@gmail.com
printf '\n[aissasell]\nServer = https://aissasell.github.io/arch/$arch\n' | sudo tee -a /etc/pacman.conf
sudo pacman -Syu pray
```

### Prebuilt Standalone Binaries

```sh
# Linux & macOS
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/aissasell/pray/releases/latest/download/pray-installer.sh | sh
```

```powershell
# Windows (PowerShell)
powershell -ExecutionPolicy Bypass -c "irm https://github.com/aissasell/pray/releases/latest/download/pray-installer.ps1 | iex"
```

### Build and Install from Source

```bash
cargo install --git https://github.com/aissasell/pray
```

Or compile a release binary:

```bash
git clone https://github.com/aissasell/pray
cd pray
cargo build --release
# binary at ./target/release/pray
```

## Quick Start

Run `pray` immediately — it auto-detects your location via `ipwho.is` and calculates today's prayer times locally:

```bash
pray
```

For completely offline usage with saved defaults, run the interactive setup wizard:

```bash
pray init
```

### Example `config.toml`

Path: `$XDG_CONFIG_HOME/pray/config.toml` (fallback: `~/.config/pray/config.toml`). Legacy `[api]` sections from older versions are silently ignored.

```toml
[location]
# Option A: fixed coordinates (100% offline when timezone is also set)
# lat = 33.9652
# lon = -86.0322
# label = "Gadsden, Alabama"
# timezone = "America/Chicago"

# Option B: city and country (geocoded via Open-Meteo and cached for 30 days)
# city = "London"
# country = "United Kingdom"

# Leave [location] unset to auto-detect via ipwho.is.

[defaults]
method = "mwl"          # Calculation method slug or numeric ID (0-5, 7-23)
school = "shafi"        # "shafi" ("standard") or "hanafi"
high_lat = "angle-based" # "angle-based", "middle-of-night", "one-seventh", or "none"
hijri_source = "aladhan" # "aladhan" (30d monthly cache) or "local" (zero HTTP)
hijri_shift = 0         # Offline/local day shift in -2..=+2
time_format = "24h"     # "24h" or "12h"
icons = "auto"          # "auto", "nerd", "emoji", "ascii", or "none"
color = "auto"          # "auto", "always", or "never"

# Optional per-prayer minute offsets (-60..=60)
# [tune]
# fajr = -2
# dhuhr = 1
```

Precedence order: **CLI flags > environment variables (`PRAY_TZ`, `PRAY_METHOD`, `PRAY_SCHOOL`, `PRAY_HIGH_LAT`, `PRAY_HIJRI_SOURCE`, `PRAY_HIJRI_SHIFT`, `PRAY_TIME_FORMAT`, `PRAY_ICONS`, `NO_COLOR`, `CLICOLOR_FORCE`) > `config.toml` > defaults**.

## Usage Examples

```bash
# Today's prayer times (uses config default or ipwho.is auto-detection)
pray

# Fully offline calculation (zero HTTP requests)
pray --lat 33.9652 --lon -86.0322 --tz America/Chicago --hijri-source local

# Single-line output for shell prompts (Starship, tmux, Waybar)
pray --oneline --icons nerd

# Include auxiliary times (Imsak, Midnight, Last Third) & prohibited times
pray --all

# Explicit city and country (geocoded via Open-Meteo, cached 30 days)
pray --city "London" --country "UK"

# Explicit coordinates (timezone resolved via Open-Meteo and cached 30 days)
pray --lat 21.4225 --lon 39.8262

# Force IP auto-detection (overrides saved config default)
pray --auto

# 12-hour format & date navigation
pray --12h
pray --tomorrow
pray --date 2026-03-01

# Calculation method, juristic school, high-latitude rule, and Hijri shift
pray --method isna --school hanafi --high-lat one-seventh --hijri-shift -1

# Icon and color overrides
pray --icons ascii --color never
pray --icons emoji

# Bypass cache read and refresh cached location/timezone data
pray --no-cache

# Manage configuration
pray config path
pray config show
pray config set location.timezone America/Chicago
pray config set defaults.school hanafi
pray config set tune.fajr -2
pray config unset location.city

# Manage local XDG cache (~/.cache/pray)
pray cache status
pray cache clear
```

## Calculation Methods

Pass any case-insensitive slug or numeric ID (`0-5`, `7-23`) via `--method` / `-m` (or `defaults.method` in `config.toml`), for example `pray --method isna` or `pray --method 2`:

| ID | Slug | Fajr | Maghrib | Isha | Authority / Method |
| -- | --- | --- | --- | --- | --- |
| `0` | `jafari` | `16.0°` | `4.0°` | `14.0°` | Shia Ithna-Ashari (Leva Institute, Qum) — Jafari midnight |
| `1` | `karachi` | `18.0°` | sunset | `18.0°` | University of Islamic Sciences, Karachi |
| `2` | `isna` | `15.0°` | sunset | `15.0°` | Islamic Society of North America |
| `3` | `mwl` *(default)* | `18.0°` | sunset | `17.0°` | Muslim World League |
| `4` | `makkah` | `18.5°` | sunset | `90m` (`120m` Ramadan) | Umm Al-Qura University, Makkah |
| `5` | `egypt` | `19.5°` | sunset | `17.5°` | Egyptian General Authority of Survey |
| `7` | `tehran` | `17.7°` | `4.5°` | `14.0°` | Institute of Geophysics, University of Tehran — Jafari midnight |
| `8` | `gulf` | `19.5°` | sunset | `90m` | Gulf Region |
| `9` | `kuwait` | `18.0°` | sunset | `17.5°` | Kuwait |
| `10` | `qatar` | `18.0°` | sunset | `90m` | Qatar |
| `11` | `singapore` | `20.0°` | sunset | `18.0°` | Majlis Ugama Islam Singapura |
| `12` | `france` | `12.0°` | sunset | `12.0°` | Union des Organisations Islamiques de France |
| `13` | `turkey` | `18.0°` | sunset | `17.0°` | Diyanet Isleri Baskanligi |
| `14` | `russia` | `16.0°` | sunset | `15.0°` | Spiritual Administration of Muslims of Russia |
| `15` | `moonsighting` | `18.0°` | `+3m` | `18.0°` | Moonsighting Committee Worldwide (`+5m` Dhuhr safety) |
| `16` | `dubai` | `18.2°` | sunset | `18.2°` | Dubai |
| `17` | `jakim` | `20.0°` | sunset | `18.0°` | JAKIM (Malaysia) |
| `18` | `tunisia` | `18.0°` | sunset | `18.0°` | Tunisia |
| `19` | `algeria` | `18.0°` | sunset | `17.0°` | Algeria |
| `20` | `kemenag` | `20.0°` | sunset | `18.0°` | KEMENAG (Indonesia) |
| `21` | `morocco` | `19.0°` | sunset | `17.0°` | Morocco |
| `22` | `portugal` | `18.0°` | `+3m` | `77m` | Comunidade Islamica de Lisboa |
| `23` | `jordan` | `18.0°` | `+5m` | `18.0°` | Ministry of Awqaf, Jordan |

### Exit Codes

| Code | Meaning                                                   |
| ---- | --------------------------------------------------------- |
| `0`  | Success                                                   |
| `1`  | Runtime, network, HTTP (`429`/`5xx`), or parse error      |
| `2`  | CLI usage or validation error                             |
| `3`  | Invalid or incomplete `config.toml`                       |
| `4`  | Location resolution error (geocoding / IP lookup failed)  |

## Shell Prompt Integration

Use `--oneline` to display the next obligatory prayer countdown on a single line in Starship, tmux, or Waybar. Prayer times are computed locally in microseconds; cached/stale location and timezone data work offline without printing an offline footer, HTTP timeouts tighten to `300 ms`, and unrecoverable cold misses stay silent so prompts never stall or show errors.

Example `~/.config/starship.toml` snippet:

```toml
# Place $custom.pray wherever you want in your prompt format
format = "$directory$git_branch$custom.pray$character"

[custom.pray]
command = "pray --oneline --icons nerd"
when = true
style = "bold cyan"
format = "[$output]($style) "
```

_(Prefer a fixed icon? Pass `--icons none` and let Starship draw `symbol = "󰖔 "`.)_

For tmux and Waybar snippets, see the [Shell Prompt & Status Bars guide](https://aissasell.github.io/pray/guides/prompt-integration/).

## Privacy & Offline Behavior

- **Prayer times are calculated 100% locally** on your machine — coordinates are never sent to a prayer-time API.
- By default, `pray` fetches the Gregorian month's adjusted Hijri calendar from AlAdhan (`https://api.aladhan.com/v1/gToHCalendar/{month}/{year}` — no coordinates sent) and caches it for 30 days under `hijri/`. If offline, it falls back to the stale cache or local tabular calculation + `defaults.hijri_shift`. Pass `--hijri-source local` (or set `defaults.hijri_source = "local"`) to disable this request; `--oneline` never calls AlAdhan.
- When resolving `--city`/`--country`, `pray` queries Open-Meteo's keyless geocoding API (`https://geocoding-api.open-meteo.com/v1/search`) and caches the result (including timezone) for 30 days.
- When using explicit `--lat`/`--lon` without `--tz` or `location.timezone`, `pray` queries Open-Meteo (`https://api.open-meteo.com/v1/forecast?timezone=auto`) once to look up the IANA timezone and caches it for 30 days. If offline on a cold cache, it falls back to your host system timezone (or UTC) with a warning on `stderr`.
- When no fixed location is provided via CLI flags or `config.toml` (or when `--auto` is passed), `pray` makes an HTTPS request to `https://ipwho.is/` to detect your approximate location and timezone (cached for 30 minutes).
- **For zero network traffic**, configure `location.lat`, `location.lon`, `location.timezone`, and `defaults.hijri_source = "local"` in `config.toml` (or pass `--lat`, `--lon`, `--tz`, and `--hijri-source local`).

## License

MIT — see [LICENSE](LICENSE).
