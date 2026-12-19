//! What the runner saw: either a response or a transport failure. Never both, never neither, so
//! a run cannot claim a status code it did not receive.

use std::{str::FromStr, time::Duration};

use crate::name::UnknownName;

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

impl FailureKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Timeout => "timeout",
            Self::Dns => "dns",
            Self::Connection => "connection",
            Self::Tls => "tls",
            Self::BodyTooLarge => "body_too_large",
            Self::Other => "other",
        }
    }
}

impl FromStr for FailureKind {
    type Err = UnknownName;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "timeout" => Ok(Self::Timeout),
            "dns" => Ok(Self::Dns),
            "connection" => Ok(Self::Connection),
            "tls" => Ok(Self::Tls),
            "body_too_large" => Ok(Self::BodyTooLarge),
            "other" => Ok(Self::Other),
            _ => Err(UnknownName(name.to_owned())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failure_kind_names_round_trip() {
        for kind in [
            FailureKind::Timeout,
            FailureKind::Dns,
            FailureKind::Connection,
            FailureKind::Tls,
            FailureKind::BodyTooLarge,
            FailureKind::Other,
        ] {
            assert_eq!(kind.as_str().parse::<FailureKind>(), Ok(kind));
        }
    }
}
