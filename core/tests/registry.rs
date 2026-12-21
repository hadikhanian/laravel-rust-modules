use std::fs;

use laravel_rust_modules_core::{Error, ModuleMetadata, ModuleRegistry};
use tempfile::TempDir;

fn module(name: &'static str, priority: i32) -> ModuleMetadata {
    ModuleMetadata::new(name, priority)
}

#[test]
fn missing_status_file_means_every_module_is_disabled() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    let registry = ModuleRegistry::load(&path, [module("Alpha", 0), module("Beta", 10)]).unwrap();

    assert!(!path.exists());
    assert!(!registry.is_enabled("Alpha"));
    assert!(!registry.is_enabled("Beta"));
    assert!(registry.enabled_names().is_empty());
}

#[test]
fn modules_are_sorted_by_priority_and_ties_keep_declaration_order() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    let registry = ModuleRegistry::load(
        &path,
        [
            module("Late", 20),
            module("FirstTie", 5),
            module("SecondTie", 5),
        ],
    )
    .unwrap();
    let names: Vec<_> = registry.modules().map(ModuleMetadata::name).collect();

    assert_eq!(names, ["FirstTie", "SecondTie", "Late"]);
}

#[test]
fn enabled_state_is_case_insensitive_and_sorted_by_priority() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"beta":true,"ALPHA":true,"Gamma":false}"#).unwrap();
    let registry = ModuleRegistry::load(
        &path,
        [module("Alpha", 20), module("Beta", 10), module("Gamma", 5)],
    )
    .unwrap();

    assert!(registry.is_enabled("alpha"));
    assert!(!registry.is_enabled("Gamma"));
    assert_eq!(registry.enabled_names(), ["Beta", "Alpha"]);
}

#[test]
fn unknown_enabled_module_is_rejected() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Ghost":true}"#).unwrap();
    let error = ModuleRegistry::load(&path, [module("Alpha", 0)]).unwrap_err();

    assert!(matches!(error, Error::UnknownEnabledModule { name } if name == "Ghost"));
}

#[test]
fn unknown_disabled_keys_are_preserved_when_toggling() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Alpha":false,"Ghost":false}"#).unwrap();
    let registry = ModuleRegistry::load(&path, [module("Alpha", 0)]).unwrap();

    registry.set_enabled("alpha", true).unwrap();

    let statuses: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(statuses["Alpha"], true);
    assert_eq!(statuses["Ghost"], false);
    assert!(statuses.get("alpha").is_none());
}

#[test]
fn malformed_status_json_is_rejected_without_rewriting_the_file() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    let original = r#"{"Alpha":true,"#;
    fs::write(&path, original).unwrap();
    let error = ModuleRegistry::load(&path, [module("Alpha", 0)]).unwrap_err();

    assert!(matches!(error, Error::InvalidStatusJson { .. }));
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
}

#[test]
fn non_boolean_status_value_is_rejected() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Alpha":"yes"}"#).unwrap();
    let error = ModuleRegistry::load(&path, [module("Alpha", 0)]).unwrap_err();

    assert!(matches!(error, Error::InvalidStatusJson { .. }));
}

#[test]
fn duplicate_module_names_are_case_insensitive() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    let error = ModuleRegistry::load(&path, [module("Alpha", 0), module("alpha", 1)]).unwrap_err();

    assert!(matches!(error, Error::DuplicateModule { name } if name == "alpha"));
}

#[test]
fn invalid_module_name_is_rejected() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    let error = ModuleRegistry::load(&path, [module("Bad Name", 0)]).unwrap_err();

    assert!(matches!(error, Error::InvalidModuleName { name } if name == "Bad Name"));
}

#[test]
fn enabling_an_unknown_module_is_rejected_and_writes_nothing() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Alpha":false}"#).unwrap();
    let registry = ModuleRegistry::load(&path, [module("Alpha", 0)]).unwrap();
    let before = fs::read_to_string(&path).unwrap();

    let error = registry.set_enabled("Ghost", true).unwrap_err();

    assert!(matches!(error, Error::UnknownModule { name } if name == "Ghost"));
    assert_eq!(fs::read_to_string(&path).unwrap(), before);
}

#[test]
fn setting_state_updates_the_shared_snapshot_and_file() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    let registry = ModuleRegistry::load(&path, [module("Alpha", 0)]).unwrap();
    let clone = registry.clone();

    registry.set_enabled("Alpha", true).unwrap();

    assert!(clone.is_enabled("Alpha"));
    assert_eq!(clone.enabled_names(), ["Alpha"]);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&fs::read_to_string(path).unwrap()).unwrap(),
        serde_json::json!({"Alpha": true})
    );
}
