//! Core domain model and contracts for zack.
//!
//! This crate is deliberately dependency-light: every other crate depends on it,
//! so changes here should be rare and compile fast.

pub mod config;
pub mod error;
pub mod model;
pub mod providers;
pub mod source;

pub use error::{Error, Result};

/// This build's version. Release builds from `main` get a version of their own (see
/// `.github/workflows/release.yml`), so it can differ from the crate's.
pub const VERSION: &str = match option_env!("ZACK_VERSION") {
    Some(v) => v,
    None => env!("CARGO_PKG_VERSION"),
};
