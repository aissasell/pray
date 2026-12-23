---
title: Calculation Methods & Schools
description: Supported astronomical calculation method slugs, IslamicAPI numeric IDs, and juristic schools for Asr.
---

## Calculation Methods (`--method` / `defaults.method`)

`pray` accepts any case-insensitive slug below or a raw numeric ID (`u16`) passed directly to IslamicAPI:

| Slug | ID | Authority / Method |
| --- | --- | --- |
| `jafari` | `0` | Shia Ithna-Ashari (Leva Institute, Qum) |
| `karachi` | `1` | University of Islamic Sciences, Karachi |
| `isna` | `2` | Islamic Society of North America |
| `mwl` *(default)* | `3` | Muslim World League |
| `makkah` | `4` | Umm Al-Qura University, Makkah |
| `egypt` | `5` | Egyptian General Authority of Survey |
| `tehran` | `7` | Institute of Geophysics, University of Tehran |
| `gulf` | `8` | Gulf Region |
| `kuwait` | `9` | Kuwait |
| `qatar` | `10` | Qatar |
| `singapore` | `11` | Majlis Ugama Islam Singapura |
| `france` | `12` | Union des Organisations Islamiques de France |
| `turkey` | `13` | Diyanet Isleri Baskanligi |
| `russia` | `14` | Spiritual Administration of Muslims of Russia |
| `moonsighting` | `15` | Moonsighting Committee Worldwide |
| `dubai` | `16` | Dubai |
| `jakim` | `17` | JAKIM (Malaysia) |
| `tunisia` | `18` | Tunisia |
| `algeria` | `19` | Algeria |
| `kemenag` | `20` | KEMENAG (Indonesia) |
| `morocco` | `21` | Morocco |
| `portugal` | `22` | Comunidade Islamica de Lisboa |
| `jordan` | `23` | Ministry of Awqaf, Jordan |

Any other numeric ID (for example `--method 99`) is forwarded directly to IslamicAPI as a custom method ID.

## Juristic Schools (`--school` / `defaults.school`)

The juristic school (*Madhhab*) determines the Asr prayer shadow length factor and maps to IslamicAPI's integer `school` query parameter:

| CLI Value | IslamicAPI `school` ID | Description |
| --- | --- | --- |
| `shafi` *(default)* / `standard` | `1` | Standard shadow factor of 1 (Shafi, Maliki, Hanbali) |
| `hanafi` | `2` | Shadow factor of 2 (Hanafi) |

```sh
# Use ISNA with the Hanafi school for Asr
pray --method isna --school hanafi

# Persist defaults in config.toml
pray config set defaults.method makkah
pray config set defaults.school shafi
```
