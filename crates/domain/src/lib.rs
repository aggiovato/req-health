//! Pure ReqHealth rules, shared by the runner, the API, the CLI and (where useful) the web client.
//!
//! What lives here: where a check points ([`target`]), the rules a response must meet
//! ([`assertion`]), what was observed ([`observation`]) and how the two are compared
//! ([`evaluation`]). The run lifecycle (`queued → running → completed | interrupted`) joins with the
//! API, kept apart from the outcome (`passed | failed | error`).
//!
//! What never lives here: HTTP clients, SQL, clocks, Axum or Leptos types. Anything that needs the
//! outside world receives it as a plain value.

pub mod assertion;
pub mod evaluation;
pub mod observation;
pub mod target;
