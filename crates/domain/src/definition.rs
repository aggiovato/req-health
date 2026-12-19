//! What one run executes: the request to make and the rules its response must meet. A check owns
//! one; a run keeps a copy of the one it ran with.

use crate::{assertion::AssertionSet, target::Target};

/// A request and its rules, both already validated.
#[derive(Debug, Clone, PartialEq)]
pub struct Definition {
    pub target: Target,
    pub assertions: AssertionSet,
}
