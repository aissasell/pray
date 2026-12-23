---
title: Icons & Colors
description: Configure Nerd Font, emoji, ASCII, or plain output along with ANSI color policies and NO_COLOR / CLICOLOR_FORCE handling.
---

`pray` is designed to look crisp in modern terminals while degrading cleanly in scripts, pipes, and minimal environments.

## Icon Modes (`--icons`)

Select an icon set with `--icons <MODE>`, `PRAY_ICONS`, or `defaults.icons` in `config.toml`:

| Mode | Behavior |
| --- | --- |
| `auto` *(default)* | Uses `nerd` on an interactive TTY; degrades to `ascii` when `stdout` is piped |
| `nerd` | Material Design Icons glyphs from Nerd Fonts v3+ |
| `emoji` | Standard Unicode emoji icons |
| `ascii` | Plain ASCII markers (safe in every terminal) |
| `none` | Omits all icons |

Column widths are computed using `unicode-width` so Nerd Font glyphs and double-width emojis stay aligned.

### Complete Icon Mapping

| Element | `nerd` (Codepoint) | `emoji` | `ascii` | `none` |
| --- | --- | --- | --- | --- |
| Location | `U+F034E` (`map-marker`) | `📍` | `Location :` | *(omitted)* |
| Calendar / Date | `U+F00ED` (`calendar`) | `📅` | `Date     :` | *(omitted)* |
| Settings | `U+F0493` (`cog`) | `⚙️` | `Settings :` | *(omitted)* |
| Fajr | `U+F059C` (`weather-sunset-up`) | `🌅` | `[F]` | *(omitted)* |
| Sunrise | `U+F059A` (`weather-sunset`) | `🌄` | `[R]` | *(omitted)* |
| Dhuhr | `U+F0599` (`weather-sunny`) | `☀️` | `[D]` | *(omitted)* |
| Asr | `U+F0595` (`weather-partly-cloudy`) | `🌤️` | `[A]` | *(omitted)* |
| Maghrib | `U+F059B` (`weather-sunset-down`) | `🌇` | `[M]` | *(omitted)* |
| Isha | `U+F0594` (`weather-night`) | `🌙` | `[I]` | *(omitted)* |
| Auxiliary / Qiyam | `U+F0150` (`clock-outline`) | `🕰️` | `[*]` | *(omitted)* |
| Prohibited time | `U+F00AD` (`block-helper`) | `⛔` | `[!]` | *(omitted)* |
| Next indicator | `◀` (`U+25C0`) | `◀` | `<--` | `<--` |

## Color Modes (`--color`)

Control ANSI color output with `--color <WHEN>` or `defaults.color` in `config.toml`:

- **`auto` *(default)*:**
  1. If `NO_COLOR` is set and non-empty → **disable** color.
  2. Else if `CLICOLOR_FORCE` is set, non-empty, and not `"0"` → **enable** color.
  3. Else enable color only when `stdout` is an interactive terminal (`IsTerminal`).
- **`always`:** Always emit ANSI color codes, even when piped.
- **`never`:** Never emit ANSI color codes, regardless of environment variables or TTY.

## Examples

```sh
# Force Nerd Font icons while disabling ANSI colors
pray --icons nerd --color never

# Use emoji icons in a terminal without a Nerd Font
pray --icons emoji

# Force colored ASCII output when piping to less -R
pray --icons ascii --color always | less -R
```
