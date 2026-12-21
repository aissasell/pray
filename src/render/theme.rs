use owo_colors::OwoColorize;

use crate::domain::options::ColorMode;

/// Resolves whether ANSI color codes should be emitted per `spec.md` §7.6.
pub fn resolve_use_color(
    mode: ColorMode,
    no_color: Option<&str>,
    clicolor_force: Option<&str>,
    is_tty: bool,
) -> bool {
    match mode {
        ColorMode::Always => true,
        ColorMode::Never => false,
        ColorMode::Auto => {
            if no_color.is_some_and(|v| !v.is_empty()) {
                false
            } else if clicolor_force.is_some_and(|v| !v.is_empty() && v != "0") {
                true
            } else {
                is_tty
            }
        }
    }
}

/// Conditional ANSI styling wrapper emitting zero escape codes when disabled.
#[derive(Debug, Clone, Copy)]
pub struct Theme {
    enabled: bool,
}

impl Theme {
    /// Creates a new [`Theme`].
    pub fn new(enabled: bool) -> Self {
        Self { enabled }
    }

    pub fn header(&self, text: &str) -> String {
        if self.enabled {
            text.bold().cyan().to_string()
        } else {
            text.to_string()
        }
    }

    pub fn dim(&self, text: &str) -> String {
        if self.enabled {
            text.dimmed().to_string()
        } else {
            text.to_string()
        }
    }

    pub fn next(&self, text: &str) -> String {
        if self.enabled {
            text.bold().green().to_string()
        } else {
            text.to_string()
        }
    }

    pub fn section(&self, text: &str) -> String {
        if self.enabled {
            text.bold().yellow().to_string()
        } else {
            text.to_string()
        }
    }

    pub fn warning(&self, text: &str) -> String {
        if self.enabled {
            text.red().to_string()
        } else {
            text.to_string()
        }
    }

    pub fn time(&self, text: &str) -> String {
        if self.enabled {
            text.bold().to_string()
        } else {
            text.to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_resolution_matches_spec() {
        assert!(resolve_use_color(ColorMode::Always, Some("1"), None, false));
        assert!(!resolve_use_color(ColorMode::Never, None, Some("1"), true));
        assert!(!resolve_use_color(
            ColorMode::Auto,
            Some("1"),
            Some("1"),
            true
        ));
        assert!(resolve_use_color(ColorMode::Auto, None, Some("1"), false));
        assert!(!resolve_use_color(ColorMode::Auto, None, Some("0"), false));
        assert!(resolve_use_color(ColorMode::Auto, None, None, true));
        assert!(!resolve_use_color(ColorMode::Auto, None, None, false));
    }
}
