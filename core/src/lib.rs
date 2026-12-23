//! Framework-independent module metadata, ordering, and activation state.
//!
//! This crate has no dependency on `laravel-rust`. Applications that need provider
//! registration and console commands should use `laravel-rust-modules`.

#![forbid(unsafe_code)]

mod diagnose;
mod error;
mod metadata;
mod registry;

pub use diagnose::{Diagnosis, Finding, Level, diagnose};
pub use error::{Error, Result};
pub use metadata::ModuleMetadata;
pub use registry::ModuleRegistry;

/// Conventional filename for the module activation state.
pub const MODULES_STATUSES_FILE: &str = "modules_statuses.json";
