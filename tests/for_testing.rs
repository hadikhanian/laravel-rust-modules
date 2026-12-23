use laravel::Application;
use laravel::foundation::Providers;
use laravel::testing::prelude::*;
use laravel_rust_modules::{Error, ModuleController, ModuleDefinition, ModuleServiceProvider};

fn register(_providers: &mut Providers) {}

fn definitions() -> [ModuleDefinition; 2] {
    [
        ModuleDefinition::new("Billing", 10, register),
        ModuleDefinition::new("Catalog", 20, register).requires(&["Billing"]),
    ]
}

#[test]
fn only_the_named_modules_start_enabled_and_no_file_is_involved() {
    let controller = ModuleController::for_testing(definitions(), &["Billing"]).unwrap();

    assert!(controller.is_enabled("Billing"));
    assert!(!controller.is_enabled("Catalog"));
    assert_eq!(controller.enabled_names(), ["Billing"]);
    assert!(controller.registry().path().is_none());
}

#[test]
fn state_changes_stay_in_memory() {
    let controller = ModuleController::for_testing(definitions(), &["Billing"]).unwrap();

    controller.set_enabled("Catalog", true).unwrap();

    assert_eq!(controller.enabled_names(), ["Billing", "Catalog"]);
    assert_eq!(controller.requirements("Catalog"), ["Billing"]);
}

#[test]
fn requirements_still_apply() {
    let controller = ModuleController::for_testing(definitions(), &[]).unwrap();
    let error = controller.set_enabled("Catalog", true).unwrap_err();

    assert!(matches!(error, Error::UnmetRequirement { .. }), "{error}");
}

#[test]
fn unknown_enabled_modules_are_rejected() {
    let error = ModuleController::for_testing(definitions(), &["Ghost"]).unwrap_err();

    assert!(
        matches!(error, Error::UnknownEnabledModule { .. }),
        "{error}"
    );
}

#[tokio::test]
async fn a_testing_controller_drives_the_commands() {
    let controller = ModuleController::for_testing(definitions(), &["Billing"]).unwrap();
    let services = controller.clone();
    let app = Application::configure()
        .with_providers(move |providers| {
            providers.add(ModuleServiceProvider::new(services));
        })
        .create();
    let result = app.command("module:list --json").await;
    result.assert_successful();

    let inventory: Vec<serde_json::Value> = serde_json::from_str(result.output()).unwrap();

    assert_eq!(inventory[0]["enabled"], true);
    assert_eq!(inventory[1]["enabled"], false);
}

#[tokio::test]
async fn doctor_needs_a_path_when_state_lives_in_memory() {
    let controller = ModuleController::for_testing(definitions(), &["Billing"]).unwrap();
    let services = controller.clone();
    let app = Application::configure()
        .with_providers(move |providers| {
            providers.add(ModuleServiceProvider::new(services));
        })
        .create();

    app.command("module:doctor")
        .await
        .assert_failed()
        .assert_error_output_contains("pass `--path <file>`");
}
