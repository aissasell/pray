use std::time::Duration;

use crate::error::{redact_secrets, PrayError};

/// Default TCP/TLS connect timeout for HTTP requests.
pub const DEFAULT_CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// Default response read timeout for HTTP requests.
pub const DEFAULT_READ_TIMEOUT: Duration = Duration::from_secs(10);

/// Tightened total request timeout budget used in `--oneline` prompt mode.
pub const ONELINE_TIMEOUT: Duration = Duration::from_millis(300);

/// Minimal synchronous HTTP transport seam.
///
/// Implementations must redact sensitive query parameters (such as `api_key`)
/// before formatting any error message.
pub trait HttpClient {
    /// Performs an HTTP GET request expecting a JSON response body.
    fn get_json(&self, url: &str, query: &[(&str, &str)]) -> Result<String, PrayError>;
}

/// Production HTTP client backed by `ureq` with pure-Rust TLS.
#[derive(Debug, Clone)]
pub struct UreqHttpClient {
    agent: ureq::Agent,
}

impl Default for UreqHttpClient {
    fn default() -> Self {
        Self::new(DEFAULT_CONNECT_TIMEOUT, DEFAULT_READ_TIMEOUT)
    }
}

impl UreqHttpClient {
    /// Creates a new [`UreqHttpClient`] with explicit connect and read timeouts.
    pub fn new(connect_timeout: Duration, read_timeout: Duration) -> Self {
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(connect_timeout)
            .timeout_read(read_timeout)
            .user_agent(&format!("pray/{}", env!("CARGO_PKG_VERSION")))
            .build();
        Self { agent }
    }

    /// Creates a new [`UreqHttpClient`] capped to a single overall request timeout.
    pub fn with_total_timeout(timeout: Duration) -> Self {
        let agent = ureq::AgentBuilder::new()
            .timeout(timeout)
            .user_agent(&format!("pray/{}", env!("CARGO_PKG_VERSION")))
            .build();
        Self { agent }
    }
}

impl HttpClient for UreqHttpClient {
    fn get_json(&self, url: &str, query: &[(&str, &str)]) -> Result<String, PrayError> {
        let mut request = self.agent.get(url).set("Accept", "application/json");
        for (key, value) in query {
            request = request.query(key, value);
        }

        match request.call() {
            Ok(response) => response
                .into_string()
                .map_err(|err| PrayError::Network(redact_secrets(&err.to_string()))),
            Err(ureq::Error::Status(status, response)) => match status {
                401 | 403 => Err(PrayError::Auth(
                    "invalid or unauthorized IslamicAPI key; verify your key with `pray init` or ISLAMICAPI_KEY".to_string(),
                )),
                429 => Err(PrayError::Api {
                    status,
                    message: "rate limit exceeded; try again later or rely on cached data"
                        .to_string(),
                }),
                _ => {
                    let reason = response.status_text().to_string();
                    let message = if reason.is_empty() {
                        "upstream server returned an error".to_string()
                    } else {
                        redact_secrets(&reason)
                    };
                    Err(PrayError::Api { status, message })
                }
            },
            Err(ureq::Error::Transport(transport)) => {
                Err(PrayError::Network(redact_secrets(&transport.to_string())))
            }
        }
    }
}
