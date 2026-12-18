//! What the runner saw: either a response or a transport failure. Never both, never neither, so
//! a run cannot claim a status code it did not receive.

use std::time::Duration;

/// The result of one HTTP operation against a target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Observation {
    /// A complete response arrived within the limits.
    Response(ObservedResponse),
    /// The operation did not produce a usable response.
    Failure(TransportFailure),
}

impl Observation {
    /// How long the HTTP operation took (not counting time spent waiting in a queue).
    pub fn duration(&self) -> Duration {
        match self {
            Self::Response(response) => response.duration,
            Self::Failure(failure) => failure.duration,
        }
    }
}

/// A response read in full, within the body limit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservedResponse {
    pub status: u16,
    pub duration: Duration,
    pub body: Vec<u8>,
}

/// Why no usable response was observed, with a sanitized technical detail (no credentials).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransportFailure {
    pub kind: FailureKind,
    pub duration: Duration,
    pub detail: String,
}

/// The category of a transport failure (spec §6.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureKind {
    /// The operation did not finish within the timeout.
    Timeout,
    /// The host name could not be resolved.
    Dns,
    /// No connection could be established (refused, reset, unreachable).
    Connection,
    /// The TLS handshake or certificate validation failed.
    Tls,
    /// The response body exceeded the size limit; it was not evaluated.
    BodyTooLarge,
    /// Any other failure of the HTTP operation.
    Other,
}
