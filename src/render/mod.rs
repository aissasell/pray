pub mod icons;
pub mod oneline;
pub mod theme;

pub use oneline::render_oneline;

use std::io::Write;

use unicode_width::UnicodeWidthStr;

use crate::domain::options::{EffectiveIconMode, TimeFormat};
use crate::domain::prayer::{format_time, PrayerName};
use crate::domain::schedule::{NextPrayerInfo, ScheduleView};
use crate::error::PrayError;
use crate::render::icons::icon_set;
use crate::render::theme::Theme;

/// Concrete terminal rendering configuration.
#[derive(Debug, Clone, Copy)]
pub struct RenderOptions {
    /// Emit ANSI color sequences.
    pub use_color: bool,
    /// Concrete icon set to display.
    pub icon_mode: EffectiveIconMode,
    /// 24-hour or 12-hour clock formatting.
    pub time_format: TimeFormat,
    /// Show auxiliary and prohibited times.
    pub show_all: bool,
}

/// Renders a [`ScheduleView`] to `writer`.
pub fn render_schedule(
    writer: &mut impl Write,
    view: &ScheduleView,
    opts: &RenderOptions,
) -> Result<(), PrayError> {
    let icons = icon_set(opts.icon_mode);
    let theme = Theme::new(opts.use_color);
    let divider = icons.divider_char.repeat(46);

    let greg = view.schedule.date.gregorian.format("%a, %d %b %Y");
    let hijri = format!(
        "{} {} {} {}",
        view.schedule.date.hijri.day,
        view.schedule.date.hijri.month_name_en,
        view.schedule.date.hijri.year,
        view.schedule.date.hijri.designation
    );
    let tz_display = match view.schedule.timezone_abbr.as_deref() {
        Some(abbr) if !abbr.is_empty() => format!("{} ({abbr})", view.schedule.timezone),
        _ => view.schedule.timezone.clone(),
    };

    // Header lines
    writeln!(writer)?;
    write_header_line(writer, icons.location, &theme.header(&view.location_label))?;
    write_header_line(
        writer,
        icons.calendar,
        &format!("{greg}{}{hijri}", icons.sep),
    )?;
    write_header_line(
        writer,
        icons.settings,
        &theme.dim(&format!(
            "{}{}{}{}{}",
            view.schedule.method_label, icons.sep, view.schedule.school, icons.sep, tz_display
        )),
    )?;
    writeln!(writer)?;
    writeln!(writer, "  {}", theme.dim(&divider))?;

    let icon_col_width = match opts.icon_mode {
        EffectiveIconMode::Nerd => 3,
        EffectiveIconMode::Emoji => 4,
        EffectiveIconMode::Ascii => 5,
        EffectiveIconMode::None => 0,
    };
    let time_col_width = match opts.time_format {
        TimeFormat::H24 => 5,
        TimeFormat::H12 => 8,
    };

    let next_today = match &view.next_prayer {
        Some(NextPrayerInfo::Today { prayer, countdown }) => Some((*prayer, countdown.as_str())),
        _ => None,
    };

    let rows: [(&str, &str, Option<PrayerName>, bool); 6] = [
        (icons.fajr, "Fajr", Some(PrayerName::Fajr), false),
        (icons.sunrise, "Sunrise", None, true),
        (icons.dhuhr, "Dhuhr", Some(PrayerName::Dhuhr), false),
        (icons.asr, "Asr", Some(PrayerName::Asr), false),
        (icons.maghrib, "Maghrib", Some(PrayerName::Maghrib), false),
        (icons.isha, "Isha", Some(PrayerName::Isha), false),
    ];

    for (icon, label, prayer_opt, non_obligatory) in rows {
        let raw_time = match prayer_opt {
            Some(name) => view.schedule.times.obligatory(name),
            None => view.schedule.times.sunrise.as_str(),
        };
        let formatted_time = format_time(raw_time, opts.time_format);
        let is_next = matches!(
            (prayer_opt, next_today),
            (Some(p), Some((np, _))) if p == np
        );

        let icon_cell = format_padded(icon, icon_col_width);
        let label_cell = format_padded(label, 12);
        let time_cell = format_padded(&formatted_time, time_col_width);

        if is_next {
            let countdown = next_today.map(|(_, c)| c).unwrap_or("");
            let line = format!(
                "  {icon_cell}{label_cell}{time_cell}   {} next ({countdown})",
                icons.next
            );
            writeln!(writer, "{}", theme.next(&line))?;
        } else if non_obligatory {
            let line = format!("  {icon_cell}{label_cell}{time_cell}   (non-obligatory)");
            writeln!(writer, "{}", theme.dim(&line))?;
        } else {
            writeln!(
                writer,
                "  {icon_cell}{label_cell}{}",
                theme.time(&time_cell)
            )?;
        }
    }

    writeln!(writer, "  {}", theme.dim(&divider))?;

    // Post-Isha wrap-around footer
    match &view.next_prayer {
        Some(NextPrayerInfo::TomorrowFajr { time, countdown }) => {
            let formatted = format_time(time, opts.time_format);
            let msg = format!(
                "  {} Next: Fajr (tomorrow) {formatted} ({countdown})",
                icons.next
            );
            writeln!(writer, "{}", theme.next(&msg))?;
        }
        Some(NextPrayerInfo::TomorrowUnavailable) => {
            writeln!(
                writer,
                "  {}",
                theme.dim("Next: Fajr (tomorrow) — time unavailable offline")
            )?;
        }
        _ => {}
    }

    if opts.show_all {
        render_auxiliary_section(writer, view, opts, icon_col_width, time_col_width, &theme)?;
        render_prohibited_section(writer, view, opts, icon_col_width, &theme)?;
    }

    if view.is_stale {
        writeln!(writer, "  {}", theme.dim("(offline — showing cached data)"))?;
    }

    Ok(())
}

fn render_auxiliary_section(
    writer: &mut impl Write,
    view: &ScheduleView,
    opts: &RenderOptions,
    icon_col_width: usize,
    time_col_width: usize,
    theme: &Theme,
) -> Result<(), PrayError> {
    let icons = icon_set(opts.icon_mode);
    let aux_entries: [(&str, Option<&str>); 5] = [
        ("Imsak", view.schedule.times.imsak.as_deref()),
        ("Sunset", view.schedule.times.sunset.as_deref()),
        ("Midnight", view.schedule.times.midnight.as_deref()),
        ("First Third", view.schedule.times.first_third.as_deref()),
        ("Last Third", view.schedule.times.last_third.as_deref()),
    ];
    let present: Vec<(&str, &str)> = aux_entries
        .into_iter()
        .filter_map(|(label, val)| val.map(|t| (label, t)))
        .collect();
    if present.is_empty() {
        return Ok(());
    }

    writeln!(writer)?;
    writeln!(writer, "  {}", theme.section("Auxiliary Times"))?;
    let icon_cell = format_padded(icons.auxiliary, icon_col_width);
    for (label, raw_time) in present {
        let label_cell = format_padded(label, 12);
        let time_cell = format_padded(&format_time(raw_time, opts.time_format), time_col_width);
        writeln!(writer, "  {icon_cell}{label_cell}{time_cell}")?;
    }
    Ok(())
}

fn render_prohibited_section(
    writer: &mut impl Write,
    view: &ScheduleView,
    opts: &RenderOptions,
    icon_col_width: usize,
    theme: &Theme,
) -> Result<(), PrayError> {
    let Some(prohibited) = view.schedule.prohibited_times.as_ref() else {
        return Ok(());
    };
    let entries = [
        ("Sunrise", prohibited.sunrise.as_ref()),
        ("Zawal", prohibited.zawal.as_ref()),
        ("Sunset", prohibited.sunset.as_ref()),
    ];
    let present: Vec<(&str, &crate::domain::prayer::TimeInterval)> = entries
        .into_iter()
        .filter_map(|(label, val)| val.map(|v| (label, v)))
        .collect();
    if present.is_empty() {
        return Ok(());
    }

    let icons = icon_set(opts.icon_mode);
    writeln!(writer)?;
    writeln!(writer, "  {}", theme.warning("Prohibited Times"))?;
    let icon_cell = format_padded(icons.prohibited, icon_col_width);
    for (label, interval) in present {
        let label_cell = format_padded(label, 12);
        let start = format_time(&interval.start, opts.time_format);
        let end = format_time(&interval.end, opts.time_format);
        writeln!(writer, "  {icon_cell}{label_cell}{start} – {end}")?;
    }
    Ok(())
}

fn write_header_line(writer: &mut impl Write, icon: &str, text: &str) -> Result<(), PrayError> {
    if icon.is_empty() {
        writeln!(writer, "  {text}")?;
    } else {
        writeln!(writer, "  {icon} {text}")?;
    }
    Ok(())
}

fn format_padded(value: &str, target_width: usize) -> String {
    if target_width == 0 {
        return String::new();
    }
    let width = UnicodeWidthStr::width(value);
    if width >= target_width {
        format!("{value} ")
    } else {
        format!("{value}{}", " ".repeat(target_width - width))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::options::JuristicSchool;
    use crate::domain::prayer::{
        DateInfo, HijriDate, PrayerSchedule, PrayerTimes, ProhibitedTimes, TimeInterval,
    };
    use chrono::NaiveDate;

    fn sample_view(next: Option<NextPrayerInfo>, is_stale: bool) -> ScheduleView {
        ScheduleView {
            location_label: "London, United Kingdom".to_string(),
            schedule: PrayerSchedule {
                date: DateInfo {
                    gregorian: NaiveDate::from_ymd_opt(2026, 12, 20).expect("valid date"),
                    hijri: HijriDate {
                        day: "10".to_string(),
                        month_number: 7,
                        month_name_en: "Rajab".to_string(),
                        month_name_ar: None,
                        year: "1448".to_string(),
                        designation: "AH".to_string(),
                    },
                },
                timezone: "Europe/London".to_string(),
                timezone_abbr: Some("GMT".to_string()),
                times: PrayerTimes {
                    fajr: "06:12".to_string(),
                    sunrise: "08:03".to_string(),
                    dhuhr: "12:00".to_string(),
                    asr: "13:41".to_string(),
                    maghrib: "15:54".to_string(),
                    isha: "17:44".to_string(),
                    imsak: Some("06:02".to_string()),
                    sunset: Some("15:54".to_string()),
                    midnight: Some("23:58".to_string()),
                    first_third: Some("21:20".to_string()),
                    last_third: Some("02:35".to_string()),
                },
                prohibited_times: Some(ProhibitedTimes {
                    sunrise: Some(TimeInterval {
                        start: "08:03".to_string(),
                        end: "08:18".to_string(),
                    }),
                    zawal: Some(TimeInterval {
                        start: "11:50".to_string(),
                        end: "12:00".to_string(),
                    }),
                    sunset: Some(TimeInterval {
                        start: "15:39".to_string(),
                        end: "15:54".to_string(),
                    }),
                }),
                method_label: "MWL".to_string(),
                school: JuristicSchool::Shafi,
            },
            next_prayer: next,
            is_stale,
        }
    }

    #[test]
    fn renders_ascii_without_ansi_escapes() {
        let view = sample_view(
            Some(NextPrayerInfo::Today {
                prayer: PrayerName::Asr,
                countdown: "in 1h 24m".to_string(),
            }),
            false,
        );
        let mut buf = Vec::new();
        render_schedule(
            &mut buf,
            &view,
            &RenderOptions {
                use_color: false,
                icon_mode: EffectiveIconMode::Ascii,
                time_format: TimeFormat::H24,
                show_all: false,
            },
        )
        .expect("render");
        let out = String::from_utf8(buf).expect("utf8");
        assert!(!out.contains("\x1b["));
        assert!(out.contains("London, United Kingdom"));
        assert!(out.contains("[A]"));
        assert!(out.contains("<-- next (in 1h 24m)"));
        assert!(out.contains("(non-obligatory)"));
        assert!(!out.contains("Auxiliary Times"));
    }

    #[test]
    fn renders_all_sections_12h_and_stale_notice() {
        let view = sample_view(
            Some(NextPrayerInfo::TomorrowFajr {
                time: "06:13".to_string(),
                countdown: "in 9h 10m".to_string(),
            }),
            true,
        );
        let mut buf = Vec::new();
        render_schedule(
            &mut buf,
            &view,
            &RenderOptions {
                use_color: false,
                icon_mode: EffectiveIconMode::None,
                time_format: TimeFormat::H12,
                show_all: true,
            },
        )
        .expect("render");
        let out = String::from_utf8(buf).expect("utf8");
        assert!(out.contains("Auxiliary Times"));
        assert!(out.contains("Imsak"));
        assert!(out.contains("Prohibited Times"));
        assert!(out.contains("Zawal"));
        assert!(out.contains("6:13 AM"));
        assert!(out.contains("Next: Fajr (tomorrow)"));
        assert!(out.contains("(offline — showing cached data)"));
    }
}
