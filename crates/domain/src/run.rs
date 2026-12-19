//! The lifecycle of a run and what started it (spec §10.3). The lifecycle is kept apart from the
//! outcome ([`Outcome`](crate::evaluation::Outcome)): only a completed run has one.

use std::{fmt, str::FromStr};

use crate::name::UnknownName;

/// Where a run is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunStatus {
    /// Accepted and stored, waiting for capacity.
    Queued,
    /// The HTTP operation is in progress.
    Running,
    /// Finished with an outcome (passed, failed or error).
    Completed,
    /// The process stopped before it finished; it has no outcome and none is invented.
    Interrupted,
}

impl RunStatus {
    /// Whether the run still occupies its check (at most one active run per check, spec §11.3).
    pub fn is_active(self) -> bool {
        matches!(self, Self::Queued | Self::Running)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Completed => "completed",
            Self::Interrupted => "interrupted",
        }
    }
}

/// What asked for a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunTrigger {
    /// Someone asked for it (the panel, the API).
    Manual,
}

impl RunTrigger {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
        }
    }
}

impl FromStr for RunStatus {
    type Err = UnknownName;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "queued" => Ok(Self::Queued),
            "running" => Ok(Self::Running),
            "completed" => Ok(Self::Completed),
            "interrupted" => Ok(Self::Interrupted),
            _ => Err(UnknownName(name.to_owned())),
        }
    }
}

impl FromStr for RunTrigger {
    type Err = UnknownName;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "manual" => Ok(Self::Manual),
            _ => Err(UnknownName(name.to_owned())),
        }
    }
}

impl fmt::Display for RunStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_queued_and_running_runs_are_active() {
        assert!(RunStatus::Queued.is_active());
        assert!(RunStatus::Running.is_active());
        assert!(!RunStatus::Completed.is_active());
        assert!(!RunStatus::Interrupted.is_active());
    }

    #[test]
    fn status_names_round_trip() {
        for status in [
            RunStatus::Queued,
            RunStatus::Running,
            RunStatus::Completed,
            RunStatus::Interrupted,
        ] {
            assert_eq!(status.as_str().parse::<RunStatus>(), Ok(status));
        }
        assert!("done".parse::<RunStatus>().is_err());
    }
}
