//! Endpoint tests against a real PostgreSQL: each `#[sqlx::test]` gets a fresh database with the
//! migrations applied (`DATABASE_URL` names the server; `task db:up` starts the local one).

mod checks;
mod common;
mod health;
mod projects;
mod runs;
