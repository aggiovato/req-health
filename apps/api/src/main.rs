//! ReqHealth API entry point: telemetry, configuration, the database, the executor, recovery of
//! unfinished runs, the HTTP server and its orderly shutdown.

use anyhow::Context as _;
use req_health_api::{AppState, build_app, config::Config, db, execution::Executor, telemetry};
use req_health_runner::{HttpRunner, Limits};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    telemetry::init();

    let config = Config::from_env().context("invalid configuration")?;
    let pool = db::connect(&config.database_url)
        .await
        .context("cannot connect to PostgreSQL (is it up? `task db:up`)")?;
    db::migrate(&pool)
        .await
        .context("cannot apply the database migrations")?;

    let runner = HttpRunner::new(Limits::default()).context("cannot build the HTTP runner")?;
    let state = AppState::new(pool, Executor::new(runner, Executor::DEFAULT_CONCURRENCY));

    let recovery = state
        .runs
        .recover()
        .await
        .context("cannot recover unfinished runs")?;
    tracing::info!(
        interrupted = recovery.interrupted,
        resumed = recovery.resumed,
        "unfinished runs recovered"
    );

    let listener = TcpListener::bind(config.bind_addr)
        .await
        .with_context(|| format!("cannot listen on {}", config.bind_addr))?;
    tracing::info!(addr = %config.bind_addr, "ReqHealth API listening");

    // Runs still in flight when the server stops are dropped with the runtime; they stay
    // `running` and the next start marks them `interrupted`.
    axum::serve(listener, build_app(state))
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("HTTP server stopped with an error")
}

/// Resolves on Ctrl+C (or SIGTERM on Unix), so in-flight requests finish before the process ends.
async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(%error, "cannot listen for Ctrl+C");
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => tracing::error!(%error, "cannot listen for SIGTERM"),
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("shutting down");
}
