---
title: Shell Prompt & Status Bars
description: Integrate pray --oneline into Starship, tmux, and Waybar with instant local calculation, 300 ms HTTP timeouts, offline fallback, and silent error handling.
---

`pray` includes a single-line output mode via `--oneline` built specifically for shell prompts (such as [Starship](https://starship.rs)) and status bars (`tmux`, Waybar, Polybar).

`--oneline` is mutually exclusive with `--all`, `--tomorrow`, and `--date`.

## Output Format

Each invocation prints **exactly one line** with no borders, headers, or extra blank lines:

```sh
pray --oneline --icons nerd    # 󰖕 Asr in 1h 24m
pray --oneline --icons emoji   # 🌤️ Asr in 1h 24m
pray --oneline --icons ascii   # [A] Asr in 1h 24m
pray --oneline --icons none    # Asr in 1h 24m
```

After `Isha`, `--oneline` automatically calculates tomorrow's `Fajr` locally and wraps around (for example, `󰖜 Fajr in 7h 12m`).

Because prompts capture `stdout` over a pipe (non-TTY):

- `--color auto` emits **no ANSI escape codes**, letting your prompt apply its own styling.
- `--icons auto` degrades to `ascii`, so pass `--icons nerd` explicitly if you want dynamic per-prayer Nerd Font glyphs.

## Built-in Prompt-Safe Behavior

No extra flags are required. When `--oneline` is active, `pray`:

1. **Calculates locally in microseconds** — zero prayer-time API latency; with `location.lat`, `location.lon`, and `location.timezone` configured, zero network calls occur at all.
2. **Uses stale-cache fallback for IP/geo/timezone** — expired cache entries fall back silently when offline or rate-limited without printing any offline footer.
3. **Tightens HTTP timeout to `300 ms`** — any cold `ipwho.is` or Open-Meteo lookup uses a single `300 ms` total timeout well inside Starship's default `500 ms` `command_timeout`.
4. **Stays silent on unrecoverable failures** — prints nothing to `stdout`, suppresses `stderr` (including timezone fallback warnings), and returns a non-zero exit code so Starship hides the segment cleanly.

:::note
CLI flag syntax errors (such as `pray --oneline --all`) still print to `stderr` with exit code `2` so misconfigurations remain easy to debug.
:::

## Starship Integration

Add a custom module to `~/.config/starship.toml`:

```toml
# Place $custom.pray wherever you want in your prompt format
format = "$directory$git_branch$custom.pray$character"

[custom.pray]
command = "pray --oneline --icons nerd"
when = true
style = "bold cyan"
format = "[$output]($style) "
```

### Fixed Symbol Variant

If you prefer a single constant icon rendered by Starship instead of per-prayer glyphs, pass `--icons none`:

```toml
[custom.pray]
command = "pray --oneline --icons none"
when = true
symbol = "󰖔 "
style = "bold #e6c37a"
format = "[$symbol$output]($style) "
```

## tmux

Add `pray --oneline` to `status-right` in `~/.tmux.conf`:

```sh
set -g status-interval 60
set -g status-right "#(pray --oneline --icons nerd) | %H:%M"
```

## Waybar

Add a custom module in `~/.config/waybar/config.jsonc`:

```jsonc
"custom/pray": {
  "exec": "pray --oneline --icons nerd",
  "interval": 60
}
```
