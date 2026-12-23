use laravel::console::{Console, command};
use laravel::container::Inject;
use laravel_rust_modules_core::{ModuleMetadata, diagnose};

use crate::controller::ModuleController;

/// List compiled modules, their priorities, requirements, and activation state.
#[command("module:list")]
pub async fn list(
    /// Print the inventory as JSON.
    #[arg(long)]
    json: bool,
    /// Show only `enabled` or only `disabled` modules.
    #[arg(long, value_name = "STATE")]
    only: Option<String>,
    controller: Inject<ModuleController>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let filter = match only.as_deref() {
        None => None,
        Some(state @ ("enabled" | "disabled")) => Some(state),
        Some(other) => {
            console.error(format!(
                "Unknown state `{other}`; `--only` accepts `enabled` or `disabled`."
            ));

            return Ok(1);
        }
    };
    let modules: Vec<&ModuleMetadata> = controller
        .modules()
        .filter(|module| match filter {
            Some("enabled") => controller.is_enabled(module.name()),
            Some("disabled") => !controller.is_enabled(module.name()),
            _ => true,
        })
        .collect();

    if json {
        let entries: Vec<_> = modules
            .iter()
            .map(|module| {
                serde_json::json!({
                    "name": module.name(),
                    "priority": module.priority(),
                    "enabled": controller.is_enabled(module.name()),
                    "requires": controller.requirements(module.name()),
                })
            })
            .collect();
        let document = serde_json::to_string_pretty(&entries)?;
        console.line(document);

        return Ok(0);
    }

    if modules.is_empty() {
        console.info("No modules are compiled into this application.");

        return Ok(0);
    }

    for module in modules {
        let state = if controller.is_enabled(module.name()) {
            "enabled"
        } else {
            "disabled"
        };
        let requires = controller.requirements(module.name());

        if requires.is_empty() {
            console.line(format!(
                "{:<32} priority={:<6} {}",
                module.name(),
                module.priority(),
                state
            ));
        } else {
            console.line(format!(
                "{:<32} priority={:<6} {} requires={}",
                module.name(),
                module.priority(),
                state,
                requires.join(",")
            ));
        }
    }

    Ok(0)
}

/// Check the compiled inventory against a status file and report every problem.
#[command("module:doctor")]
pub async fn doctor(
    /// Status file to check; defaults to the file the controller loaded.
    #[arg(long, value_name = "PATH")]
    path: Option<String>,
    /// Print the report as JSON.
    #[arg(long)]
    json: bool,
    controller: Inject<ModuleController>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let path = match path {
        Some(path) => std::path::PathBuf::from(path),
        None => match controller.registry().path() {
            Some(path) => path.to_path_buf(),
            None => {
                console.error(
                    "This controller keeps module state in memory; pass `--path <file>` to check a status file.",
                );

                return Ok(1);
            }
        },
    };
    let report = diagnose(&path, controller.modules().copied());

    if json {
        let findings: Vec<_> = report
            .findings()
            .iter()
            .map(|finding| {
                serde_json::json!({
                    "level": finding.level().as_str(),
                    "code": finding.code(),
                    "message": finding.message(),
                })
            })
            .collect();
        let document = serde_json::to_string_pretty(&serde_json::json!({
            "path": report.path().display().to_string(),
            "ok": report.is_ok(),
            "errors": report.errors(),
            "warnings": report.warnings(),
            "findings": findings,
        }))?;
        console.line(document);

        return Ok(u8::from(!report.is_ok()));
    }

    for finding in report.findings() {
        console.line(format!(
            "{:<7} [{}] {}",
            finding.level().as_str(),
            finding.code(),
            finding.message()
        ));
    }

    if report.is_ok() {
        console.line(format!(
            "No problems found in `{}`.",
            report.path().display()
        ));

        return Ok(0);
    }

    console.line(format!(
        "{} error(s), {} warning(s) in `{}`.",
        report.errors(),
        report.warnings(),
        report.path().display()
    ));

    Ok(1)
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
