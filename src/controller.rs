use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use laravel::foundation::Providers;
use laravel_rust_modules_core::{ModuleMetadata, ModuleRegistry, Result};

use crate::definition::{ModuleDefinition, Seeder};

type Registration = fn(&mut Providers);
type Registrations = HashMap<&'static str, Registration>;
type Seeders = HashMap<&'static str, Seeder>;

/// Validated module inventory and its enabled state.
///
/// Clones share the same state snapshot and status-file path.
#[derive(Clone)]
pub struct ModuleController {
    registry: ModuleRegistry,
    registrations: Arc<Registrations>,
    seeders: Arc<Seeders>,
}

impl ModuleController {
    /// Load and validate the compiled inventory and its status file.
    pub fn load(
        path: impl AsRef<Path>,
        modules: impl IntoIterator<Item = ModuleDefinition>,
    ) -> Result<Self> {
        let modules: Vec<_> = modules.into_iter().collect();
        let metadata: Vec<ModuleMetadata> =
            modules.iter().map(ModuleDefinition::metadata).collect();
        let registrations = modules
            .iter()
            .map(|module| (module.metadata().name(), module.register))
            .collect();
        let seeders = modules
            .iter()
            .filter_map(|module| {
                module
                    .seeder
                    .map(|seeder| (module.metadata().name(), seeder))
            })
            .collect();

        Ok(Self {
            registry: ModuleRegistry::load(path, metadata)?,
            registrations: Arc::new(registrations),
            seeders: Arc::new(seeders),
        })
    }

    /// The underlying module registry.
    #[must_use]
    pub fn registry(&self) -> &ModuleRegistry {
        &self.registry
    }

    /// Every compiled module, ordered by priority.
    pub fn modules(&self) -> impl ExactSizeIterator<Item = &ModuleMetadata> {
        self.registry.modules()
    }

    /// Register providers for enabled modules, ordered by priority.
    pub fn register_enabled(&self, providers: &mut Providers) {
        for module in self.registry.enabled() {
            if let Some(register) = self.registrations.get(module.name()) {
                register(providers);
            }
        }
    }

    /// Canonical names of enabled modules, ordered by priority.
    #[must_use]
    pub fn enabled_names(&self) -> Vec<&'static str> {
        self.registry.enabled_names()
    }

    /// Whether a compiled module is enabled.
    #[must_use]
    pub fn is_enabled(&self, name: &str) -> bool {
        self.registry.is_enabled(name)
    }

    /// Enabled modules that define a seeder, ordered by priority.
    #[must_use]
    pub fn enabled_seeders(&self) -> Vec<(&'static str, Seeder)> {
        self.registry
            .enabled()
            .into_iter()
            .filter_map(|module| {
                let name = module.name();
                self.seeders.get(name).map(|seeder| (name, *seeder))
            })
            .collect()
    }

    /// The seeder for one compiled module.
    #[must_use]
    pub fn seeder(&self, name: &str) -> Option<(&'static str, Seeder)> {
        self.modules()
            .find(|module| module.name().eq_ignore_ascii_case(name))
            .and_then(|module| {
                let name = module.name();
                self.seeders.get(name).map(|seeder| (name, *seeder))
            })
    }

    /// Enable or disable a module and atomically persist the change.
    ///
    /// The provider set changes after the application restarts.
    pub fn set_enabled(&self, name: &str, enabled: bool) -> Result<()> {
        self.registry.set_enabled(name, enabled)
    }
}
