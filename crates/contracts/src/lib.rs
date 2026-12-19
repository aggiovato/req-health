//! The wire contract between the ReqHealth API and its clients (the Leptos panel, the CLI, CI).
//!
//! One module per resource (`projects`, `checks`, `runs`), each holding its request and response
//! types, plus the rule format shared by checks and runs (`assertions`) and the error body
//! (`error`). The API maps its records to these types; the web client deserializes them. A
//! breaking change here is a breaking change of `/api/v1`.
//!
//! Rules and results also convert to and from the domain here, so every client reads a rule the
//! same way the evaluator does.

pub mod assertions;
pub mod checks;
pub mod error;
pub mod projects;
pub mod runs;

use serde::{Deserialize, Serialize};

/// A list response: `{ "items": [...] }`, so fields can be added without breaking clients.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Items<T> {
    pub items: Vec<T>,
}
