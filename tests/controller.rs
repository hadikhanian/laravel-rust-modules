use std::fs;

use laravel::foundation::Providers;
use laravel::foundation::ServiceProvider;
use laravel_rust_modules::{ModuleController, ModuleDefinition, SeederFuture};
use tempfile::TempDir;

struct EarlyProvider;
struct LateProvider;
struct DisabledProvider;

impl ServiceProvider for EarlyProvider {}
impl ServiceProvider for LateProvider {}
impl ServiceProvider for DisabledProvider {}

fn register_early(providers: &mut Providers) {
    providers.add(EarlyProvider);
}

fn register_late(providers: &mut Providers) {
    providers.add(LateProvider);
}

fn register_disabled(providers: &mut Providers) {
    providers.add(DisabledProvider);
}

fn empty_seeder() -> SeederFuture {
    Box::pin(async { Ok(()) })
}

fn definition(name: &'static str, priority: i32, register: fn(&mut Providers)) -> ModuleDefinition {
    ModuleDefinition::new(name, priority, register)
}

fn provider_name_suffix(name: &str) -> &str {
    name.rsplit("::").next().unwrap_or(name)
}

#[test]
fn enabled_providers_register_in_priority_order() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Early":true,"Late":true,"Disabled":false}"#).unwrap();
    let controller = ModuleController::load(
        &path,
        [
            definition("Late", 20, register_late),
            definition("Early", 10, register_early),
            definition("Disabled", 5, register_disabled),
        ],
    )
    .unwrap();
    let mut providers = Providers::default();

    controller.register_enabled(&mut providers);

    let names: Vec<_> = providers.names().map(provider_name_suffix).collect();
    assert_eq!(names, ["EarlyProvider", "LateProvider"]);
}

#[test]
fn disabled_and_missing_modules_do_not_register_providers() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Disabled":false}"#).unwrap();
    let controller = ModuleController::load(
        &path,
        [
            definition("Disabled", 0, register_disabled),
            definition("Missing", 1, register_early),
        ],
    )
    .unwrap();
    let mut providers = Providers::default();

    controller.register_enabled(&mut providers);

    assert_eq!(providers.names().count(), 0);
}

#[test]
fn enabled_names_follow_priority_order() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Early":true,"Late":true}"#).unwrap();
    let controller = ModuleController::load(
        &path,
        [
            definition("Late", 20, register_late),
            definition("Early", 10, register_early),
        ],
    )
    .unwrap();

    assert_eq!(controller.enabled_names(), ["Early", "Late"]);
}

#[test]
fn enabled_seeders_follow_priority_and_skip_disabled_modules() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Late":true,"Early":true,"Disabled":false}"#).unwrap();
    let controller = ModuleController::load(
        &path,
        [
            definition("Late", 20, register_late).with_seeder(empty_seeder),
            definition("Early", 10, register_early).with_seeder(empty_seeder),
            definition("Disabled", 5, register_disabled).with_seeder(empty_seeder),
        ],
    )
    .unwrap();

    let names: Vec<_> = controller
        .enabled_seeders()
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(names, ["Early", "Late"]);
}

#[test]
fn toggling_state_is_visible_to_controller_clones() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    let controller =
        ModuleController::load(&path, [definition("Early", 10, register_early)]).unwrap();
    let clone = controller.clone();

    controller.set_enabled("early", true).unwrap();

    assert!(clone.is_enabled("Early"));
}
