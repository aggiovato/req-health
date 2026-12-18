//! Structured logs through `tracing`. `RUST_LOG` filters them; the default keeps the API at
//! `info` and its dependencies at `warn`.

use tracing_subscriber::EnvFilter;

const DEFAULT_FILTER: &str = "warn,req_health_api=info,tower_http=info";

/// Installs the global subscriber. Call once, first thing in `main`.
pub fn init() {
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(DEFAULT_FILTER));
    tracing_subscriber::fmt().with_env_filter(filter).init();
}
