//! The PostgreSQL pool, the embedded migrations and the error every repository returns.

use sqlx::{PgPool, postgres::PgPoolOptions};

/// Connections kept by the pool: plenty for one person and ten concurrent runs.
const MAX_CONNECTIONS: u32 = 10;

/// A repository could not read or write, or found a stored value it cannot interpret.
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("database error")]
    Database(#[from] sqlx::Error),
    #[error("stored data is invalid: {0}")]
    Corrupt(String),
}

/// Opens the pool. Fails fast when the database is unreachable, so startup reports it clearly.
pub async fn connect(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(MAX_CONNECTIONS)
        .connect(database_url)
        .await
}

/// Applies the migrations in `apps/api/migrations` that are not applied yet.
pub async fn migrate(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!().run(pool).await
}
