use std::process::ExitCode;

use thiserror::Error;

/// Unified typed error for `pray`.
#[derive(Debug, Error)]
pub enum PrayError {
    /// Invalid CLI flag values or incompatible arguments (exit code 2).
    #[error("{0}")]
    Validation(String),

    /// Invalid or incomplete configuration file (exit code 3).
    #[error("configuration error: {0}")]
    Config(String),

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
        /// Human-readable error message.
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
            Self::Config(_) => ExitCode::from(3),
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
            | Self::Location(_)
            | Self::Parse(_)
            | Self::Io(_) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(!PrayError::Config("broken".into()).allows_stale_fallback());
        assert!(!PrayError::Validation("bad flag".into()).allows_stale_fallback());
        assert!(!PrayError::Api {
            status: 400,
            message: "bad request".into()
        }
        .allows_stale_fallback());
    }
}
