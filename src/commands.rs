use laravel::console::{Console, command};
use laravel::container::Inject;

use crate::controller::ModuleController;

/// List compiled modules, their priorities, and activation state.
#[command("module:list")]
pub async fn list(controller: Inject<ModuleController>, console: &mut Console) {
    if controller.modules().len() == 0 {
        console.info("No modules are compiled into this application.");

        return;
    }

    for module in controller.modules() {
        let state = if controller.is_enabled(module.name()) {
            "enabled"
        } else {
            "disabled"
        };

        console.line(format!(
            "{:<32} priority={:<6} {}",
            module.name(),
            module.priority(),
            state
        ));
    }
}

/// Enable a compiled module for the next application start.
#[command("module:enable")]
pub async fn enable(
    name: String,
    controller: Inject<ModuleController>,
    console: &mut Console,
) -> laravel::Result<u8> {
    change_state(&controller, console, &name, true)
}

/// Disable a compiled module for the next application start.
#[command("module:disable")]
pub async fn disable(
    name: String,
    controller: Inject<ModuleController>,
    console: &mut Console,
) -> laravel::Result<u8> {
    change_state(&controller, console, &name, false)
}

/// Run seeders for enabled modules in priority order, or one enabled module.
#[command("module:seed")]
pub async fn seed(
    name: Option<String>,
    controller: Inject<ModuleController>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let seeders = match name {
        Some(name) => {
            if !controller
                .modules()
                .any(|module| module.name().eq_ignore_ascii_case(&name))
            {
                console.error(format!("Unknown module `{name}`."));

                return Ok(1);
            }

            if !controller.is_enabled(&name) {
                console.error(format!("Module `{name}` is disabled."));

                return Ok(1);
            }

            match controller.seeder(&name) {
                Some(seeder) => vec![seeder],
                None => {
                    console.error(format!("Module `{name}` does not define a seeder."));

                    return Ok(1);
                }
            }
        }
        None => controller.enabled_seeders(),
    };

    if seeders.is_empty() {
        console.info("No enabled modules define a seeder.");

        return Ok(0);
    }

    for (name, seeder) in seeders {
        if let Err(error) = seeder().await {
            console.error(format!("Seeder for module `{name}` failed: {error:#}"));

            return Ok(1);
        }

        console.line(format!("Seeded module `{name}`."));
    }

    Ok(0)
}

fn change_state(
    controller: &ModuleController,
    console: &mut Console,
    name: &str,
    enabled: bool,
) -> laravel::Result<u8> {
    let action = if enabled { "enabled" } else { "disabled" };

    match controller.set_enabled(name, enabled) {
        Ok(()) => {
            console.success(format!(
                "Module `{name}` {action}. Restart the application for provider changes; run migrations after enabling modules that add migrations."
            ));

            Ok(0)
        }
        Err(error) => {
            console.error(error.to_string());

            Ok(1)
        }
    }
}
