---
title: Calculation Methods & Schools
description: Astronomical parameters for all 23 built-in calculation methods, juristic schools, and high-latitude adjustment rules.
---

## Calculation Methods (`--method` / `defaults.method`)

`pray` calculates all 23 methods locally in pure Rust. Pass any case-insensitive slug or numeric ID (`0-5`, `7-23`) — unknown IDs are rejected with exit code `2`.

| ID | Slug | Fajr | Maghrib | Isha | Authority / Method |
| --- | --- | --- | --- | --- | --- |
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

## Juristic Schools (`--school` / `defaults.school`)

The juristic school (*Madhhab*) determines the Asr shadow length multiplier:

| CLI Value | Shadow Factor | Description |
| --- | --- | --- |
| `shafi` *(default)* / `standard` | `1.0` | Standard shadow factor of 1 (Shafi, Maliki, Hanbali) |
| `hanafi` | `2.0` | Shadow factor of 2 (Hanafi) |

## High-Latitude Adjustment (`--high-lat` / `defaults.high_lat`)

At latitudes above `48°` (or whenever twilight angles cannot be reached during summer), `pray` applies one of the following rules:

| Value | Description |
| --- | --- |
| `angle-based` *(default)* | Limits Fajr/Isha to `angle / 60` of the night duration. |
| `middle-of-night` | Caps Fajr/Isha at the midpoint of the night (`1/2`). |
| `one-seventh` | Caps Fajr/Isha at one-seventh of the night (`1/7`). |
| `none` | Uses pure astronomical twilight unless the sun never reaches the angle. |

```sh
# Use ISNA by slug or numeric ID
pray --method isna
pray --method 2

# Use ISNA with Hanafi Asr and one-seventh high-latitude adjustment
pray --method isna --school hanafi --high-lat one-seventh

# Persist defaults in config.toml
pray config set defaults.method makkah
pray config set defaults.school shafi
pray config set defaults.high_lat angle-based
```
