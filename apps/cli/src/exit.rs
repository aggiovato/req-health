//! Process exit codes, so scripts and CI can act on the outcome without parsing the report.

use std::process::ExitCode;

use req_health_domain::evaluation::Outcome;

/// 2: the arguments do not describe a valid check (clap uses the same code for its own errors).
pub fn invalid_arguments() -> ExitCode {
    ExitCode::from(2)
}

/// 3: no usable response, or the runner could not start.
pub fn operational_error() -> ExitCode {
    ExitCode::from(3)
}

/// 0 passed (even with warnings), 1 failed, 3 operational error.
pub fn for_outcome(outcome: Outcome) -> ExitCode {
    match outcome {
        Outcome::Passed { .. } => ExitCode::SUCCESS,
        Outcome::Failed => ExitCode::FAILURE,
        Outcome::Error(_) => operational_error(),
    }
}
