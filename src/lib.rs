//! Module inventory and runtime activation control for `laravel-rust`.
//!
//! Modules are compiled crates. This package does not discover or load code at
//! runtime; it validates a compiled inventory, reads the enabled set from
//! `modules_statuses.json`, and registers providers for enabled modules only.
//!
//! ```no_run
//! use laravel::Application;
//! use laravel_rust_modules::{
//!     ModuleController, ModuleDefinition, ModuleServiceProvider,
//! };
//!
//! fn register_catalog(providers: &mut laravel::foundation::Providers) {
//!     // providers.add(catalog::CatalogServiceProvider);
//! }
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let modules = ModuleController::load(
//!     "modules_statuses.json",
//!     [ModuleDefinition::new("Catalog", 10, register_catalog)],
//! )?;
//! let services = modules.clone();
//!
//! let _app = Application::configure()
//!     .with_providers(move |providers| {
//!         modules.register_enabled(providers);
//!         providers.add(ModuleServiceProvider::new(services));
//!     })
//!     .create();
//! # Ok(())
//! # }
//! ```

#![forbid(unsafe_code)]

mod commands;
mod controller;
mod definition;
mod provider;

pub use laravel_rust_modules_core::{
    Diagnosis, Error, Finding, Level, MODULES_STATUSES_FILE, ModuleMetadata, ModuleRegistry,
    Result, diagnose,
};

pub use controller::ModuleController;
pub use definition::{ModuleDefinition, Seeder, SeederFuture};
pub use provider::ModuleServiceProvider;
