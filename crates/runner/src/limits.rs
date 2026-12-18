//! The bounds of one HTTP operation. Starting values from the spec (§11.3), configurable.

use std::time::Duration;

/// Bounds applied to every observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Total time for the operation: connecting, sending and reading the whole body.
    pub timeout: Duration,
    /// Largest response body read; a longer one is a failure, never a truncated success.
    pub max_body_bytes: usize,
}

impl Limits {
    pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);
    pub const DEFAULT_MAX_BODY_BYTES: usize = 1024 * 1024;
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            timeout: Self::DEFAULT_TIMEOUT,
            max_body_bytes: Self::DEFAULT_MAX_BODY_BYTES,
        }
    }
}
