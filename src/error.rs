use std::fmt;
use std::process::ExitCode;

use thiserror::Error;

/// URL where users can generate an IslamicAPI key.
pub const API_KEY_DASHBOARD_URL: &str = "https://islamicapi.com/dashboard/api-key/";

/// Wrapper for sensitive string values such as API keys.
///
/// `Debug` and `Display` always redact the inner secret.
#[derive(Clone, PartialEq, Eq)]
pub struct SecretString(String);

impl SecretString {
    /// Creates a new [`SecretString`].
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Exposes the underlying secret value.
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// Returns a masked representation showing only the last 4 characters when long enough.
    pub fn masked(&self) -> String {
        let chars: Vec<char> = self.0.chars().collect();
        if chars.len() <= 4 {
            "****".to_string()
        } else {
            let tail: String = chars[chars.len() - 4..].iter().collect();
            format!("****{tail}")
        }
    }
}

impl fmt::Debug for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretString(***)")
    }
}

impl fmt::Display for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.masked())
    }
}

/// Replaces any `api_key=<value>` query parameter occurrence with `api_key=REDACTED`.
pub fn redact_secrets(input: &str) -> String {
    const NEEDLE: &str = "api_key=";
    let mut output = String::with_capacity(input.len());
    let mut remaining = input;

    while let Some(idx) = remaining.find(NEEDLE) {
        output.push_str(&remaining[..idx + NEEDLE.len()]);
        output.push_str("REDACTED");
        let after_key = &remaining[idx + NEEDLE.len()..];
        let end = after_key
            .find(|c: char| c == '&' || c.is_whitespace() || c == '"' || c == '\'' || c == ')')
            .unwrap_or(after_key.len());
        remaining = &after_key[end..];
    }

    output.push_str(remaining);
    output
}

/// Unified typed error for `pray`.
#[derive(Debug, Error)]
pub enum PrayError {
    /// Invalid CLI flag values or incompatible arguments (exit code 2).
    #[error("{0}")]
    Validation(String),

    /// Invalid or incomplete configuration file (exit code 3).
    #[error("configuration error: {0}")]
    Config(String),

    /// Missing or unauthorized API key (exit code 3).
    #[error("authentication error: {0}")]
    Auth(String),

    /// Failure resolving coordinates via geocoding or IP lookup (exit code 4).
    #[error("location error: {0}")]
    Location(String),

    /// DNS, TLS, connection, or timeout error (exit code 1).
    #[error("network error: {0}")]
    Network(String),

    /// Non-success HTTP or upstream JSON status response (exit code 1).
    #[error("API error (HTTP {status}): {message}")]
    Api {
        /// HTTP status code returned by the upstream server.
        status: u16,
        /// Sanitized human-readable message.
        message: String,
    },

    /// Unexpected or malformed upstream JSON payload (exit code 1).
    #[error("failed to parse upstream response: {0}")]
    Parse(String),

    /// Filesystem or terminal I/O error (exit code 1).
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

impl PrayError {
    /// Maps this error to the documented CLI exit code.
    pub fn exit_code(&self) -> ExitCode {
        match self {
            Self::Validation(_) => ExitCode::from(2),
            Self::Config(_) | Self::Auth(_) => ExitCode::from(3),
            Self::Location(_) => ExitCode::from(4),
            Self::Network(_) | Self::Api { .. } | Self::Parse(_) | Self::Io(_) => ExitCode::from(1),
        }
    }

    /// Returns `true` when this error is transient and eligible for stale-cache fallback.
    pub fn allows_stale_fallback(&self) -> bool {
        match self {
            Self::Network(_) => true,
            Self::Api { status, .. } => *status == 429 || (500..=599).contains(status),
            Self::Validation(_)
            | Self::Config(_)
            | Self::Auth(_)
            | Self::Location(_)
            | Self::Parse(_)
            | Self::Io(_) => false,
        }
    }
}

/// Builds the actionable error for a missing IslamicAPI key.
pub fn missing_api_key_error() -> PrayError {
    PrayError::Auth(format!(
        "no IslamicAPI key configured. Generate one at {API_KEY_DASHBOARD_URL}, then run `pray init` or set ISLAMICAPI_KEY."
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_string_masks_and_redacts_debug() {
        let long = SecretString::new("abcdef123456");
        assert_eq!(long.masked(), "****3456");
        assert_eq!(long.to_string(), "****3456");
        assert_eq!(format!("{long:?}"), "SecretString(***)");
        assert_eq!(long.expose(), "abcdef123456");

        let short = SecretString::new("1234");
        assert_eq!(short.masked(), "****");
    }

    #[test]
    fn redact_secrets_strips_api_key_values() {
        let raw =
            "GET https://islamicapi.com/api/v1/prayer-time/?lat=1&api_key=supersecret&lon=2 failed";
        assert_eq!(
            redact_secrets(raw),
            "GET https://islamicapi.com/api/v1/prayer-time/?lat=1&api_key=REDACTED&lon=2 failed"
        );
        let at_end = "url?api_key=tailsecret";
        assert_eq!(redact_secrets(at_end), "url?api_key=REDACTED");
    }

    #[test]
    fn exit_codes_match_spec() {
        assert_eq!(
            PrayError::Validation("bad".into()).exit_code(),
            ExitCode::from(2)
        );
        assert_eq!(
            PrayError::Config("bad".into()).exit_code(),
            ExitCode::from(3)
        );
        assert_eq!(PrayError::Auth("bad".into()).exit_code(), ExitCode::from(3));
        assert_eq!(
            PrayError::Location("bad".into()).exit_code(),
            ExitCode::from(4)
        );
        assert_eq!(
            PrayError::Network("bad".into()).exit_code(),
            ExitCode::from(1)
        );
        assert_eq!(
            PrayError::Api {
                status: 503,
                message: "down".into()
            }
            .exit_code(),
            ExitCode::from(1)
        );
        assert_eq!(
            PrayError::Parse("bad".into()).exit_code(),
            ExitCode::from(1)
        );
    }

    #[test]
    fn stale_fallback_only_allows_transient_errors() {
        assert!(PrayError::Network("timeout".into()).allows_stale_fallback());
        assert!(PrayError::Api {
            status: 429,
            message: "rate limited".into()
        }
        .allows_stale_fallback());
        assert!(PrayError::Api {
            status: 502,
            message: "bad gateway".into()
        }
        .allows_stale_fallback());
        assert!(!PrayError::Auth("invalid key".into()).allows_stale_fallback());
        assert!(!PrayError::Config("broken".into()).allows_stale_fallback());
        assert!(!PrayError::Validation("bad flag".into()).allows_stale_fallback());
        assert!(!PrayError::Api {
            status: 400,
            message: "bad request".into()
        }
        .allows_stale_fallback());
    }
}
