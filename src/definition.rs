use std::future::Future;
use std::pin::Pin;

use laravel::foundation::Providers;
use laravel_rust_modules_core::ModuleMetadata;

/// Future returned by a module seeder.
pub type SeederFuture = Pin<Box<dyn Future<Output = laravel::Result<()>> + Send>>;

/// Function pointer to a module seeder.
pub type Seeder = fn() -> SeederFuture;

/// A compiled module and the function that registers its providers.
#[derive(Clone, Copy)]
pub struct ModuleDefinition {
    metadata: ModuleMetadata,
    pub(crate) register: fn(&mut Providers),
    pub(crate) seeder: Option<Seeder>,
}

impl ModuleDefinition {
    /// Define a module with a stable name, priority, and provider registration.
    ///
    /// Lower priorities register first.
    #[must_use]
    pub const fn new(name: &'static str, priority: i32, register: fn(&mut Providers)) -> Self {
        Self {
            metadata: ModuleMetadata::new(name, priority),
            register,
            seeder: None,
        }
    }

    /// Attach a seeder that `module:seed` can run.
    ///
    /// The seeder is responsible for its own transaction and idempotency.
    #[must_use]
    pub const fn with_seeder(mut self, seeder: Seeder) -> Self {
        self.seeder = Some(seeder);
        self
    }

    /// Declare the modules that must be compiled and enabled for this one to run.
    ///
    /// The controller rejects an inventory whose requirements are unknown or
    /// form a cycle, refuses to enable a module while a requirement is
    /// disabled, and refuses to disable a module that an enabled module needs.
    #[must_use]
    pub const fn requires(mut self, requires: &'static [&'static str]) -> Self {
        self.metadata = self.metadata.with_requires(requires);
        self
    }

    /// Module metadata.
    #[must_use]
    pub const fn metadata(&self) -> ModuleMetadata {
        self.metadata
    }
}
