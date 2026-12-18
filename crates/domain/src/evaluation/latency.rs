//! Latency rules: the HTTP operation took at most the threshold. Whether breaking it fails the run
//! or only warns is the assertion's severity, not this module's concern.

use std::time::Duration;

use super::{Mismatch, Verdict};
use crate::assertion::LatencyThreshold;

pub(super) fn judge(threshold: LatencyThreshold, actual: Duration) -> Verdict {
    if actual <= threshold.limit() {
        Verdict::Passed
    } else {
        Verdict::Failed(Mismatch::TooSlow { actual })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exactly_the_threshold_passes() {
        let threshold = LatencyThreshold::new(Duration::from_millis(500)).unwrap();
        assert_eq!(
            judge(threshold, Duration::from_millis(500)),
            Verdict::Passed
        );
    }

    #[test]
    fn slower_than_the_threshold_fails_with_the_duration() {
        let threshold = LatencyThreshold::new(Duration::from_millis(500)).unwrap();
        let actual = Duration::from_millis(842);
        assert_eq!(
            judge(threshold, actual),
            Verdict::Failed(Mismatch::TooSlow { actual })
        );
    }
}
