use std::fs;

use laravel::Application;
use laravel::foundation::Providers;
use laravel::testing::prelude::*;
use laravel_rust_modules::{ModuleController, ModuleDefinition, ModuleServiceProvider};
use tempfile::TempDir;

fn register(_providers: &mut Providers) {}

fn application(path: &std::path::Path) -> (Application, ModuleController) {
    let controller = ModuleController::load(
        path,
        [
            ModuleDefinition::new("Billing", 10, register),
            ModuleDefinition::new("Catalog", 20, register).requires(&["Billing"]),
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
async fn enabling_is_refused_while_a_requirement_is_disabled() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Billing":false}"#).unwrap();
    let (app, controller) = application(&path);

    app.command("module:enable Catalog")
        .await
        .assert_failed()
        .assert_error_output_contains("requires `Billing`, which is disabled");

    assert!(!controller.is_enabled("Catalog"));
}

#[tokio::test]
async fn disabling_is_refused_while_a_dependent_module_is_enabled() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Billing":true,"Catalog":true}"#).unwrap();
    let (app, controller) = application(&path);

    app.command("module:disable Billing")
        .await
        .assert_failed()
        .assert_error_output_contains("required by enabled module `Catalog`");

    assert!(controller.is_enabled("Billing"));
}

#[tokio::test]
async fn disabling_the_dependent_module_first_succeeds() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Billing":true,"Catalog":true}"#).unwrap();
    let (app, controller) = application(&path);

    app.command("module:disable Catalog")
        .await
        .assert_successful();
    app.command("module:disable Billing")
        .await
        .assert_successful();

    assert!(controller.enabled_names().is_empty());
}

#[tokio::test]
async fn list_names_the_requirements_of_each_module() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    let (app, _controller) = application(&path);

    app.command("module:list")
        .await
        .assert_successful()
        .assert_output_contains("requires=Billing");
}

#[tokio::test]
async fn list_json_describes_the_inventory() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Billing":true}"#).unwrap();
    let (app, _controller) = application(&path);
    let result = app.command("module:list --json").await;
    result.assert_successful();

    let inventory: Vec<serde_json::Value> = serde_json::from_str(result.output()).unwrap();

    assert_eq!(inventory.len(), 2);
    assert_eq!(inventory[0]["name"], "Billing");
    assert_eq!(inventory[0]["priority"], 10);
    assert_eq!(inventory[0]["enabled"], true);
    assert_eq!(inventory[0]["requires"], serde_json::json!([]));
    assert_eq!(inventory[1]["name"], "Catalog");
    assert_eq!(inventory[1]["enabled"], false);
    assert_eq!(inventory[1]["requires"], serde_json::json!(["Billing"]));
}

#[tokio::test]
async fn list_only_filters_by_state() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Billing":true}"#).unwrap();
    let (app, _controller) = application(&path);

    app.command("module:list --only=enabled")
        .await
        .assert_successful()
        .assert_output_contains("Billing")
        .assert_output_missing("Catalog");
    app.command("module:list --only=disabled")
        .await
        .assert_successful()
        .assert_output_contains("Catalog");
}

#[tokio::test]
async fn list_rejects_an_unknown_state() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    let (app, _controller) = application(&path);

    app.command("module:list --only=sideways")
        .await
        .assert_failed()
        .assert_error_output_contains("`--only` accepts `enabled` or `disabled`");
}

#[tokio::test]
async fn doctor_passes_for_a_consistent_configuration() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Billing":true}"#).unwrap();
    let (app, _controller) = application(&path);

    app.command("module:doctor")
        .await
        .assert_successful()
        .assert_output_contains("No problems found");
}

#[tokio::test]
async fn doctor_reports_a_stale_entry_as_a_warning_and_still_passes() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Billing":true,"Retired":false}"#).unwrap();
    let (app, _controller) = application(&path);

    app.command("module:doctor")
        .await
        .assert_successful()
        .assert_output_contains("stale-status-entry")
        .assert_output_contains("Retired");
}

#[tokio::test]
async fn doctor_checks_another_status_file_when_given_a_path() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Billing":true}"#).unwrap();
    let other = directory.path().join("staging.json");
    fs::write(&other, r#"{"Ghost":true}"#).unwrap();
    let (app, _controller) = application(&path);
    let result = app
        .command(&format!("module:doctor --path {} --json", other.display()))
        .await;
    result.assert_failed();

    let report: serde_json::Value = serde_json::from_str(result.output()).unwrap();

    assert_eq!(report["ok"], false);
    assert_eq!(report["errors"], 1);
    assert_eq!(report["findings"][0]["code"], "unknown-enabled-module");
    assert_eq!(report["path"], other.display().to_string());
}

#[tokio::test]
async fn doctor_reports_malformed_json_instead_of_failing_to_start() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Billing":true}"#).unwrap();
    let broken = directory.path().join("broken.json");
    fs::write(&broken, "{ not json").unwrap();
    let (app, _controller) = application(&path);
    let result = app
        .command(&format!("module:doctor --path {} --json", broken.display()))
        .await;
    result.assert_failed();

    let report: serde_json::Value = serde_json::from_str(result.output()).unwrap();

    assert_eq!(report["findings"][0]["code"], "status-file-invalid");
}
