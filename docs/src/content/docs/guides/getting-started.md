---
title: Getting Started
description: Install pray, obtain an IslamicAPI key, configure defaults with pray init, and view your first daily prayer schedule.
---

`pray` is a fast, single-binary Rust CLI that fetches Islamic prayer times from [IslamicAPI](https://islamicapi.com) (`https://islamicapi.com/api/v1/prayer-time/`) and formats them cleanly for your terminal or shell prompt.

## Prerequisites

- **Rust toolchain** (Rust 2021 edition) if installing from source via Cargo
- **An IslamicAPI key** — generate a free key at [islamicapi.com/dashboard/api-key/](https://islamicapi.com/dashboard/api-key/)
- **A Nerd Font (optional)** — such as JetBrainsMono Nerd Font or FiraCode Nerd Font for crisp `nerd` glyphs (you can also use `--icons emoji`, `--icons ascii`, or `--icons none`)

## Installation

### Install from Git with Cargo

```sh
cargo install --git https://github.com/aissasell/pray.git
```

### Build from a Local Clone

```sh
git clone https://github.com/aissasell/pray.git
cd pray
cargo build --release
```

The release binary is placed at `target/release/pray`. To install it into `~/.cargo/bin`:

```sh
cargo install --path .
```

## Quick Start

### Option 1: Interactive Setup Wizard (Recommended)

```sh
pray init
```

`pray init` walks you through:

1. Your IslamicAPI key
2. Default location strategy (`IP auto-detection`, `city & country`, or `explicit latitude & longitude`)
3. Calculation method (default `mwl`)
4. Juristic school (`shafi` or `hanafi`, default `shafi`)
5. Time format (`24h` or `12h`, default `24h`)
6. Icon style (`auto`, `nerd`, `emoji`, `ascii`, or `none`, default `auto`)

It writes `$XDG_CONFIG_HOME/pray/config.toml` (typically `~/.config/pray/config.toml`) atomically with `0600` permissions on Unix.

### Option 2: Environment Variable

If you prefer not to store the key in a file:

```sh
export ISLAMICAPI_KEY="your_api_key_here"
pray
```

If you run `pray` without an API key configured, it exits with status code `3` and prints instructions pointing to `https://islamicapi.com/dashboard/api-key/`.

## First Run

```sh
# Today's prayer times using your config default or IP auto-detection
pray

# Include auxiliary times (Imsak, Midnight, Last Third) & prohibited windows
pray --all

# Format times in 12-hour AM/PM clock
pray --12h

# Query a specific city and country
pray --city "London" --country "UK"
```

## Next Steps

- Explore `--all`, date navigation, and location precedence in [Usage & Locations](/pray/guides/usage/).
- Add the next prayer countdown to Starship, tmux, or Waybar in [Shell Prompt & Status Bars](/pray/guides/prompt-integration/).
- Review icon sets and `NO_COLOR` behavior in [Icons & Colors](/pray/guides/icons-and-colors/).
- Browse the complete [CLI Options](/pray/reference/cli/), [Configuration](/pray/reference/configuration/), [Calculation Methods](/pray/reference/methods/), and [Caching](/pray/reference/caching/) references.
