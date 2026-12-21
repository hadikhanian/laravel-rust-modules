use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::controller::ModuleController;

/// Registers the module controller service and its console commands.
///
/// Add this provider after registering enabled module providers:
///
/// ```no_run
/// # use laravel::Application;
/// # use laravel_rust_modules::{ModuleController, ModuleServiceProvider};
/// # fn modules() -> ModuleController { unimplemented!() }
/// let modules = modules();
/// let services = modules.clone();
/// Application::configure().with_providers(move |providers| {
///     modules.register_enabled(providers);
///     providers.add(ModuleServiceProvider::new(services));
/// });
/// ```
pub struct ModuleServiceProvider {
    controller: ModuleController,
}

impl ModuleServiceProvider {
    /// Create a provider for the given module controller.
    #[must_use]
    pub const fn new(controller: ModuleController) -> Self {
        Self { controller }
    }

    /// The controller exposed to the application.
    #[must_use]
    pub const fn controller(&self) -> &ModuleController {
        &self.controller
    }
}

impl ServiceProvider for ModuleServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.instance(self.controller.clone());
        app.discover(env!("CARGO_CRATE_NAME"));
    }
}
