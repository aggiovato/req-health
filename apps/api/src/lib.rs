//! ReqHealth API as a library, so integration tests build the same router the binary serves.
//!
//! Layout (see `.claude/rules/api-architecture.md`): `config` and `telemetry` set the process up,
//! `http` composes the routes, and each feature (`projects`, `checks`, `runs`, …) arrives as its
//! own folder with one file per layer.

pub mod config;
pub mod http;
pub mod telemetry;
