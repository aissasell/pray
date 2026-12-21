use std::time::{SystemTime, UNIX_EPOCH};

/// Wall-clock seam enabling deterministic countdown and cache-TTL tests.
pub trait Clock {
    /// Returns the current wall-clock time.
    fn now(&self) -> SystemTime;

    /// Returns the current Unix timestamp in seconds.
    fn unix_secs(&self) -> u64 {
        self.now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }
}

/// Production clock backed by [`SystemTime::now`].
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> SystemTime {
        SystemTime::now()
    }
}
