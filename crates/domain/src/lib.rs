//! Pure ReqHealth rules, shared by the runner, the API, the CLI and (where useful) the web client.
//!
//! What lives here: where a check points ([`target`]), the rules a response must meet
//! ([`assertion`]), the two together as what a run executes ([`definition`]), what was observed
//! ([`observation`]) and how the two are compared ([`evaluation`]), and the lifecycle of a run
//! ([`run`]: `queued → running → completed | interrupted`), kept apart from its outcome
//! (`passed | failed | error`).
//!
//! What never lives here: HTTP clients, SQL, clocks, Axum or Leptos types. Anything that needs the
//! outside world receives it as a plain value.

pub mod assertion;
pub mod definition;
pub mod evaluation;
pub mod name;
pub mod observation;
pub mod run;
pub mod target;
