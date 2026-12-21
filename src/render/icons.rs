use crate::domain::options::{EffectiveIconMode, IconMode};

/// Icon glyphs matching `spec.md` §7.5 for a concrete [`EffectiveIconMode`].
#[derive(Debug, Clone, Copy)]
pub struct IconSet {
    pub location: &'static str,
    pub calendar: &'static str,
    pub settings: &'static str,
    pub fajr: &'static str,
    pub sunrise: &'static str,
    pub dhuhr: &'static str,
    pub asr: &'static str,
    pub maghrib: &'static str,
    pub isha: &'static str,
    pub auxiliary: &'static str,
    pub prohibited: &'static str,
    pub next: &'static str,
    pub divider_char: &'static str,
    pub sep: &'static str,
}

/// Resolves [`IconMode::Auto`] using terminal interactivity (`nerd` on TTY, `ascii` on pipe).
pub fn resolve_icon_mode(mode: IconMode, is_tty: bool) -> EffectiveIconMode {
    match mode {
        IconMode::Auto => {
            if is_tty {
                EffectiveIconMode::Nerd
            } else {
                EffectiveIconMode::Ascii
            }
        }
        IconMode::Nerd => EffectiveIconMode::Nerd,
        IconMode::Emoji => EffectiveIconMode::Emoji,
        IconMode::Ascii => EffectiveIconMode::Ascii,
        IconMode::None => EffectiveIconMode::None,
    }
}

/// Returns the [`IconSet`] for `mode`.
pub fn icon_set(mode: EffectiveIconMode) -> IconSet {
    match mode {
        EffectiveIconMode::Nerd => IconSet {
            location: "\u{F034E}",
            calendar: "\u{F00ED}",
            settings: "\u{F0493}",
            fajr: "\u{F059C}",
            sunrise: "\u{F059A}",
            dhuhr: "\u{F0599}",
            asr: "\u{F0595}",
            maghrib: "\u{F059B}",
            isha: "\u{F0594}",
            auxiliary: "\u{F0150}",
            prohibited: "\u{F00AD}",
            next: "\u{25C0}",
            divider_char: "─",
            sep: "  ·  ",
        },
        EffectiveIconMode::Emoji => IconSet {
            location: "📍",
            calendar: "📅",
            settings: "⚙️",
            fajr: "🌅",
            sunrise: "🌄",
            dhuhr: "☀️",
            asr: "🌤️",
            maghrib: "🌇",
            isha: "🌙",
            auxiliary: "🕰️",
            prohibited: "⛔",
            next: "◀",
            divider_char: "─",
            sep: "  ·  ",
        },
        EffectiveIconMode::Ascii => IconSet {
            location: "Location :",
            calendar: "Date     :",
            settings: "Settings :",
            fajr: "[F]",
            sunrise: "[R]",
            dhuhr: "[D]",
            asr: "[A]",
            maghrib: "[M]",
            isha: "[I]",
            auxiliary: "[*]",
            prohibited: "[!]",
            next: "<--",
            divider_char: "-",
            sep: "  |  ",
        },
        EffectiveIconMode::None => IconSet {
            location: "",
            calendar: "",
            settings: "",
            fajr: "",
            sunrise: "",
            dhuhr: "",
            asr: "",
            maghrib: "",
            isha: "",
            auxiliary: "",
            prohibited: "",
            next: "<--",
            divider_char: "-",
            sep: "  |  ",
        },
    }
}
