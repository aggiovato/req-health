//! `req-health-check`: one check from the terminal. Parses the arguments into a check, observes
//! the target once, evaluates the observation and prints the report.
//!
//! Exit codes: 0 passed (warnings allowed), 1 failed, 2 invalid arguments, 3 operational error
//! (no usable response: timeout, DNS, connection, TLS, body too large).

mod args;
mod check;
mod exit;
mod report;

use std::process::ExitCode;

use clap::Parser as _;
use req_health_domain::evaluation::evaluate;
use req_health_runner::HttpRunner;

use crate::{args::Args, check::Check};

#[tokio::main]
async fn main() -> ExitCode {
    let check = match Check::try_from(Args::parse()) {
        Ok(check) => check,
        Err(error) => {
            eprintln!("Argumentos no válidos: {error}");
            return exit::invalid_arguments();
        }
    };
    let runner = match HttpRunner::new(check.limits) {
        Ok(runner) => runner,
        Err(error) => {
            eprintln!("No se pudo preparar el cliente HTTP: {error}");
            return exit::operational_error();
        }
    };

    let observation = runner.observe(&check.definition.target).await;
    let evaluation = evaluate(check.definition.assertions.as_slice(), &observation);
    print!(
        "{}",
        report::render(&check.definition.target, &observation, &evaluation)
    );
    exit::for_outcome(evaluation.outcome)
}
