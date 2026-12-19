//! The API's features, one folder each with one file per layer. Dependencies go one way:
//! `runs` → `checks` → `projects`, and only through each feature's `mod.rs` exports.

pub mod checks;
pub mod projects;
pub mod runs;
