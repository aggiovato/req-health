//! Pure ReqHealth rules, shared by the API, its runner and (where useful) the web client.
//!
//! What lives here: what a check is, its assertions and severities, how an observed response is
//! evaluated against them, and the run lifecycle (`queued → running → completed | interrupted`)
//! kept apart from its outcome (`passed | failed | error`).
//!
//! What never lives here: HTTP, SQL, clocks, Axum or Leptos types. Anything that needs the outside
//! world receives it as a plain value.
