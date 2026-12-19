//! Checks: what to call and what «working» means for it. A check belongs to a project; changing
//! its request or rules starts a new revision, and past runs keep the one they ran with.

mod errors;
mod handlers;
mod mappers;
mod models;
mod repository;
mod repository_pg;
mod routes;
mod service;

#[cfg(test)]
pub(crate) mod fake;

pub use errors::CheckError;
pub use models::{Check, CheckChanges, CheckId, NewCheck};
pub use repository::CheckRepository;
pub use repository_pg::PgCheckRepository;
pub use routes::routes;
pub use service::CheckService;
