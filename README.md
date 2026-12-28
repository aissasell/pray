# pray

A fast, lightweight Rust CLI tool that fetches daily Islamic prayer times from [IslamicAPI](https://islamicapi.com) (`https://islamicapi.com/api/v1`) and prints them cleanly in your terminal with optional colors and Nerd Font icons.

> **Documentation:** [aissasell.github.io/pray](https://aissasell.github.io/pray/) · [CHANGELOG.md](CHANGELOG.md)

## Features

- **Daily prayer times from IslamicAPI v1** — 5 obligatory prayers (`Fajr`, `Dhuhr`, `Asr`, `Maghrib`, `Isha`) plus `Sunrise`, Gregorian & Hijri dates, and calculation metadata.
- **Next-prayer highlight & countdown** — timezone-aware (`chrono-tz`) countdown with automatic post-Isha wrap-around to tomorrow's `Fajr`.
- **Extended view (`--all`)** — optionally displays auxiliary times (`Imsak`, `Sunset`, `Midnight`, `First Third`, `Last Third / Qiyam`) and **prohibited prayer times** (`Sunrise`, `Zawal`, `Sunset` windows).
- **Flexible location resolution**:
  1. Explicit coordinates (`--lat` / `--lon`)
  2. Explicit city & country (`--city` / `--country`, geocoded automatically)
  3. Forced IP auto-detection (`--auto`)
  4. Saved default in `~/.config/pray/config.toml`
  5. Automatic IP geolocation fallback

- **Colors & Nerd Font icons with graceful fallbacks** — `--icons auto|nerd|emoji|ascii|none`, `--color auto|always|never`, full `NO_COLOR` / `CLICOLOR_FORCE` support, and automatic plain degradation when piped.
- **Date navigation** — view `--tomorrow` or any `--date YYYY-MM-DD`.
- **Fast & lightweight** — synchronous Rust binary (`ureq` + `rustls`, no Tokio runtime) with local XDG disk caching (`prayer` 24h, `geo` 30d, `ip` 30m) and automatic offline stale-cache fallback.
- **Shell prompt & status-bar mode (`--oneline`)** — single-line output for Starship, tmux, and Waybar with automatic `300 ms` total HTTP timeout, clean stale fallback without offline footer, and silent empty output on unrecoverable failures.
- **Secret-safe configuration** — `pray init` writes `config.toml` with `0600` permissions on Unix; `pray config show` masks your API key by default.

## Sample Output

Interactive terminal (default 24-hour format, Nerd Font icons):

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

ASCII fallback (`--icons ascii` or piped output):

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

## Prerequisites

1. **IslamicAPI key:** Generate a free API key at [islamicapi.com/dashboard/api-key/](https://islamicapi.com/dashboard/api-key/).
2. **Rust toolchain:** Rust 2021 edition (install via [rustup](https://rustup.rs)).
3. **Nerd Font (optional):** For crisp icons in `nerd` mode, use a patched font such as [JetBrainsMono Nerd Font](https://www.nerdfonts.com) or FiraCode Nerd Font. Without one, pass `--icons emoji`, `--icons ascii`, or `--icons none`.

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

### Option 1: Interactive setup (recommended)

```bash
pray init
```

This creates `~/.config/pray/config.toml` (with `0600` permissions on Unix) and prompts for your API key, default location strategy, calculation method, juristic school, time format, and icon style.

### Option 2: Environment variable

```bash
export ISLAMICAPI_KEY="your_api_key_here"
pray
```

### Example `config.toml`

Path: `$XDG_CONFIG_HOME/pray/config.toml` (fallback: `~/.config/pray/config.toml`).

```toml
[api]
key = "your_api_key_here"

[location]
# Leave commented out to auto-detect via IP geolocation.
# lat = 51.5074
# lon = -0.1278
# label = "London, United Kingdom"
# -- OR --
# city = "London"
# country = "United Kingdom"

[defaults]
method = "mwl"          # Calculation method slug or numeric ID
school = "shafi"        # "shafi" (alias "standard") or "hanafi"
time_format = "24h"     # "24h" or "12h"
icons = "auto"          # "auto", "nerd", "emoji", "ascii", or "none"
color = "auto"          # "auto", "always", or "never"
```

Precedence order: **CLI flags > environment variables (`ISLAMICAPI_KEY`, `PRAY_METHOD`, `PRAY_SCHOOL`, `PRAY_TIME_FORMAT`, `PRAY_ICONS`, `NO_COLOR`, `CLICOLOR_FORCE`) > `config.toml` > defaults**.

## Usage Examples

```bash
# Today's prayer times (uses config default or IP auto-detection)
pray

# Single-line output for shell prompts (Starship, tmux, Waybar)
pray --oneline --icons nerd

# Include auxiliary times (Imsak, Midnight, Last Third) & prohibited times
pray --all

# Explicit city and country (geocoded and cached for 30 days)
pray --city "London" --country "UK"

# Explicit coordinates
pray --lat 21.4225 --lon 39.8262

# Force IP auto-detection (overrides saved config default)
pray --auto

# 12-hour format
pray --12h

# Date navigation
pray --tomorrow
pray --date 2026-03-01

# Custom calculation method and juristic school
pray --method isna --school hanafi

# Icon and color overrides
pray --icons ascii --color never
pray --icons emoji

# Bypass cache read and refresh cached data
pray --no-cache

# Manage configuration (api.key is masked by default)
pray config path
pray config show
pray config set defaults.school hanafi
pray config unset location.city

# Manage local XDG cache (~/.cache/pray)
pray cache status
pray cache clear
```

### Exit Codes

| Code | Meaning                                                   |
| ---- | --------------------------------------------------------- |
| `0`  | Success                                                   |
| `1`  | Runtime, network, API (`429`/`5xx`), or parse error       |
| `2`  | CLI usage or validation error                             |
| `3`  | Authentication (`401`/`403`, missing key) or config error |
| `4`  | Location resolution error (geocoding / IP lookup failed)  |

## Shell Prompt Integration

Use `--oneline` to display the next obligatory prayer countdown on a single line in Starship, tmux, or Waybar. It automatically inherits offline stale-cache fallback (omitting the offline footer), tightens HTTP refreshes to `300 ms`, and stays silent on unrecoverable cold misses so prompts never stall or show errors.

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

## Privacy Note

- `pray` sends your latitude and longitude to `https://islamicapi.com/api/v1` to retrieve prayer times.
- When resolving `--city`/`--country`, `pray` queries Open-Meteo's keyless geocoding API (`https://geocoding-api.open-meteo.com/v1/search`) and caches the result for 30 days.
- When no fixed location is provided via CLI flags or `config.toml` (or when `--auto` is passed), `pray` makes an HTTPS request to `https://ipwho.is/` to detect your approximate location from your IP address (cached for 30 minutes).
- To avoid any IP-geolocation request, set explicit coordinates in `config.toml` or pass `--lat`/`--lon`.

## Documentation & Development

- [aissasell.github.io/pray](https://aissasell.github.io/pray/) — Astro Starlight documentation site (source in `docs/`).
- [spec.md](spec.md) — complete CLI, configuration, location, API, UX, caching, and exit-code specification.
- [architecture.md](architecture.md) — module layout, traits, DTO anti-corruption layer, crate plan, ADRs, and testing strategy.
- [CHANGELOG.md](CHANGELOG.md) — release history.

Standard validation commands:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features
cargo test
cargo test --doc
```

## License

MIT — see [LICENSE](LICENSE).
