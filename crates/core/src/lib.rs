//! Shared vocabulary for CodeMode.
//!
//! This crate holds the types every other crate speaks in: the version string,
//! the error type, and the filesystem layout. It deliberately depends on
//! nothing but `thiserror`.

#![forbid(unsafe_code)]

pub mod error;
pub mod paths;

pub use error::{Error, Result};

/// Version of the running binary, taken from the workspace manifest.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
