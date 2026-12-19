//! The error of a stored or transmitted name that maps to no variant of a domain enum.

/// A name that is not one of the enum's (`"done"` for a run status, for example).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0:?} is not a known name")]
pub struct UnknownName(pub String);
