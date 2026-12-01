//! POC — architecture hexagonale avec Laravel for Rust.
//!
//! Le crate `app` est la COQUILLE de l'hexagone : les adapters entrants
//! (`http`, `console`), les adapters sortants (`infrastructure`), les modeles
//! de persistance (`models`) et la composition root (`app.rs`).
//!
//! Le coeur, lui, est ailleurs : `crates/booking-domain` et
//! `crates/booking-application`. Ils ne dependent pas de `laravel-rust`, et
//! c'est tout l'exercice.

mod app;
pub mod config;
mod console;
pub mod http;
pub mod infrastructure;
pub mod models;
pub mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod testing;

pub use app::{configure, create};
