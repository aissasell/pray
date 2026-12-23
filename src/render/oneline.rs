use std::io::Write;

use crate::domain::prayer::PrayerName;
use crate::domain::schedule::NextPrayerInfo;
use crate::error::PrayError;
use crate::render::icons::icon_set;
use crate::render::theme::Theme;
use crate::render::RenderOptions;

/// Renders the next upcoming obligatory prayer as a single compact line.
///
/// Intended for shell prompts (such as Starship) and status bars.
/// Returns [`PrayError::Network`] without writing to `writer` when tomorrow's Fajr
/// is unavailable after Isha so prompts can cleanly hide the segment.
pub fn render_oneline(
    writer: &mut impl Write,
    next: &NextPrayerInfo,
    opts: &RenderOptions,
) -> Result<(), PrayError> {
    let icons = icon_set(opts.icon_mode);
    let theme = Theme::new(opts.use_color);

    let (icon, name, countdown) = match next {
        NextPrayerInfo::Today { prayer, countdown } => {
            let glyph = match prayer {
                PrayerName::Fajr => icons.fajr,
                PrayerName::Dhuhr => icons.dhuhr,
                PrayerName::Asr => icons.asr,
                PrayerName::Maghrib => icons.maghrib,
                PrayerName::Isha => icons.isha,
            };
            (glyph, prayer.to_string(), countdown.as_str())
        }
        NextPrayerInfo::TomorrowFajr { countdown, .. } => {
            (icons.fajr, "Fajr".to_string(), countdown.as_str())
        }
        NextPrayerInfo::TomorrowUnavailable => {
            return Err(PrayError::Network(
                "next prayer time unavailable".to_string(),
            ));
        }
    };

    let line = if icon.is_empty() {
        format!("{name} {countdown}")
    } else {
        format!("{icon} {name} {countdown}")
    };

    writeln!(writer, "{}", theme.next(&line))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::options::{EffectiveIconMode, TimeFormat};

    fn opts(icon_mode: EffectiveIconMode, use_color: bool) -> RenderOptions {
        RenderOptions {
            use_color,
            icon_mode,
            time_format: TimeFormat::H24,
            show_all: false,
        }
    }

    #[test]
    fn formats_today_prayer_across_icon_modes() {
        let next = NextPrayerInfo::Today {
            prayer: PrayerName::Asr,
            countdown: "in 1h 24m".to_string(),
        };

        let mut nerd = Vec::new();
        render_oneline(&mut nerd, &next, &opts(EffectiveIconMode::Nerd, false)).expect("nerd");
        let nerd_str = String::from_utf8(nerd).expect("utf8");
        assert_eq!(nerd_str, "\u{F0595} Asr in 1h 24m\n");
        assert_eq!(nerd_str.lines().count(), 1);

        let mut emoji = Vec::new();
        render_oneline(&mut emoji, &next, &opts(EffectiveIconMode::Emoji, false)).expect("emoji");
        assert_eq!(
            String::from_utf8(emoji).expect("utf8"),
            "🌤️ Asr in 1h 24m\n"
        );

        let mut ascii = Vec::new();
        render_oneline(&mut ascii, &next, &opts(EffectiveIconMode::Ascii, false)).expect("ascii");
        assert_eq!(
            String::from_utf8(ascii).expect("utf8"),
            "[A] Asr in 1h 24m\n"
        );

        let mut none = Vec::new();
        render_oneline(&mut none, &next, &opts(EffectiveIconMode::None, false)).expect("none");
        assert_eq!(String::from_utf8(none).expect("utf8"), "Asr in 1h 24m\n");
    }

    #[test]
    fn formats_tomorrow_fajr_and_respects_color() {
        let next = NextPrayerInfo::TomorrowFajr {
            time: "05:16".to_string(),
            countdown: "in 7h 12m".to_string(),
        };

        let mut plain = Vec::new();
        render_oneline(&mut plain, &next, &opts(EffectiveIconMode::Nerd, false)).expect("plain");
        let plain_str = String::from_utf8(plain).expect("utf8");
        assert_eq!(plain_str, "\u{F059C} Fajr in 7h 12m\n");
        assert!(!plain_str.contains("\x1b["));

        let mut colored = Vec::new();
        render_oneline(&mut colored, &next, &opts(EffectiveIconMode::None, true)).expect("color");
        let colored_str = String::from_utf8(colored).expect("utf8");
        assert!(colored_str.contains("\x1b["));
        assert!(colored_str.contains("Fajr in 7h 12m"));
    }

    #[test]
    fn tomorrow_unavailable_errors_without_writing() {
        let mut buf = Vec::new();
        let err = render_oneline(
            &mut buf,
            &NextPrayerInfo::TomorrowUnavailable,
            &opts(EffectiveIconMode::Nerd, false),
        )
        .expect_err("expected error");
        assert!(matches!(err, PrayError::Network(_)));
        assert!(buf.is_empty());
    }
}
