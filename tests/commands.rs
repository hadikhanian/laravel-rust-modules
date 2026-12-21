use std::fs;
use std::sync::{Mutex, OnceLock};

use laravel::Application;
use laravel::foundation::{Providers, ServiceProvider};
use laravel::testing::prelude::*;
use laravel_rust_modules::{
    ModuleController, ModuleDefinition, ModuleServiceProvider, SeederFuture,
};
use tempfile::TempDir;

struct EarlyProvider;
struct LateProvider;

impl ServiceProvider for EarlyProvider {}
impl ServiceProvider for LateProvider {}

fn register_early(providers: &mut Providers) {
    providers.add(EarlyProvider);
}

fn register_late(providers: &mut Providers) {
    providers.add(LateProvider);
}

fn seed_order() -> &'static Mutex<Vec<&'static str>> {
    static ORDER: OnceLock<Mutex<Vec<&'static str>>> = OnceLock::new();

    ORDER.get_or_init(|| Mutex::new(Vec::new()))
}

fn seed_early() -> SeederFuture {
    Box::pin(async {
        seed_order().lock().unwrap().push("Early");

        Ok(())
    })
}

fn seed_late() -> SeederFuture {
    Box::pin(async {
        seed_order().lock().unwrap().push("Late");

        Ok(())
    })
}

fn application(path: &std::path::Path) -> (Application, ModuleController) {
    let controller = ModuleController::load(
        path,
        [
            ModuleDefinition::new("Early", 10, register_early).with_seeder(seed_early),
            ModuleDefinition::new("Late", 20, register_late).with_seeder(seed_late),
        ],
    )
    .unwrap();
    let services = controller.clone();
    let app = Application::configure()
        .with_providers(move |providers| {
            providers.add(ModuleServiceProvider::new(services));
        })
        .create();

    (app, controller)
}

#[tokio::test]
async fn list_reports_every_module_and_its_state() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Early":true}"#).unwrap();
    let (app, _controller) = application(&path);

    app.command("module:list")
        .await
        .assert_successful()
        .assert_output_contains("Early")
        .assert_output_contains("enabled");
}

#[tokio::test]
async fn enable_and_disable_commands_persist_state() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    let (app, controller) = application(&path);

    app.command("module:enable Early")
        .await
        .assert_successful()
        .assert_error_output_contains("enabled");
    assert!(controller.is_enabled("Early"));

    app.command("module:disable Early")
        .await
        .assert_successful()
        .assert_error_output_contains("disabled");
    assert!(!controller.is_enabled("Early"));
}

#[tokio::test]
async fn seed_command_runs_enabled_seeders_in_priority_order() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Early":true,"Late":true}"#).unwrap();
    let (app, _controller) = application(&path);

    app.command("module:seed")
        .await
        .assert_successful()
        .assert_output_contains("Early")
        .assert_output_contains("Late");

    assert_eq!(&*seed_order().lock().unwrap(), &["Early", "Late"]);
}

#[tokio::test]
async fn unknown_module_exits_with_failure() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    let (app, _controller) = application(&path);

    app.command("module:enable Ghost")
        .await
        .assert_failed()
        .assert_error_output_contains("unknown module");
}
