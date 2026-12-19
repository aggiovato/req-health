//! The runner: turns a [`Target`](req_health_domain::target::Target) into an
//! [`Observation`](req_health_domain::observation::Observation), within [`Limits`].
//!
//! It never decides whether a check passed; that is the domain's evaluation. It only reports what
//! happened on the wire: a complete response, or a categorized transport failure.

mod body;
mod failure;
mod limits;
mod runner;

pub use limits::Limits;
pub use runner::{HttpRunner, RunnerError};
