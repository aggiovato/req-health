//! The error body of every failed ReqHealth request (spec §13.2). A failure of a monitored API is
//! never one of these: it is data inside a run.

use serde::{Deserialize, Serialize};

/// `{ "error": { "code": "CHECK_DISABLED", "message": "…" } }`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorBody {
    pub error: ErrorDetail,
}

/// A stable, machine-readable `code` and a technical message. Clients show their own copy for a
/// code; the message helps whoever reads the raw response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorDetail {
    pub code: String,
    pub message: String,
}
