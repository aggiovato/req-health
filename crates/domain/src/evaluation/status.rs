//! Status rules: the code received is one of the allowed ones. A 4xx or 5xx is not a failure by
//! itself; a negative test may expect it (spec §6.2).

use super::{Mismatch, Verdict};
use crate::assertion::StatusSet;

pub(super) fn judge(allowed: &StatusSet, actual: u16) -> Verdict {
    if allowed.contains(actual) {
        Verdict::Passed
    } else {
        Verdict::Failed(Mismatch::StatusNotAllowed { actual })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowed_status_passes() {
        let allowed = StatusSet::new([200, 204]).unwrap();
        assert_eq!(judge(&allowed, 204), Verdict::Passed);
    }

    #[test]
    fn other_status_fails_with_the_code_received() {
        let allowed = StatusSet::new([200]).unwrap();
        assert_eq!(
            judge(&allowed, 503),
            Verdict::Failed(Mismatch::StatusNotAllowed { actual: 503 })
        );
    }
}
