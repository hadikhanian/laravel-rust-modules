//! Framework-independent module metadata, ordering, and activation state.
//!
//! This crate has no dependency on `laravel-rust`. Applications that need provider
//! registration and console commands should use `laravel-rust-modules`.

mod error;
mod metadata;
mod registry;

pub use error::{Error, Result};
pub use metadata::ModuleMetadata;
pub use registry::ModuleRegistry;

/// Conventional filename for the module activation state.
pub const MODULES_STATUSES_FILE: &str = "modules_statuses.json";
