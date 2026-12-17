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
