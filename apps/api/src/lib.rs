//! ReqHealth API as a library, so integration tests build the same router the binary serves.
//!
//! Layout (see `.claude/rules/api-architecture.md`): `config`, `db` and `telemetry` set the process
//! up, `state` composes the services, `http` mounts the routes, `runner` bounds execution, and each
//! feature (`projects`, `checks`, `runs`) is its own folder with one file per layer.

pub mod config;
pub mod db;
pub mod error;
pub mod execution;
pub mod features;
pub mod http;
pub mod state;
pub mod telemetry;
pub mod validation;

use axum::Router;

pub use state::AppState;

/// The application the server runs, for a given state.
pub fn build_app(state: AppState) -> Router {
    http::router(state)
}
