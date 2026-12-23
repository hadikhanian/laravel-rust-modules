use std::fs;

use laravel_rust_modules_core::{Error, ModuleMetadata, ModuleRegistry};
use tempfile::TempDir;

fn module(name: &'static str, priority: i32, requires: &'static [&'static str]) -> ModuleMetadata {
    ModuleMetadata::new(name, priority).with_requires(requires)
}

fn registry(path: &std::path::Path, modules: &[ModuleMetadata]) -> Result<ModuleRegistry, Error> {
    ModuleRegistry::load(path, modules.to_vec())
}

#[test]
fn unknown_requirement_is_rejected() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    let error = registry(&path, &[module("Catalog", 0, &["Missing"])]).unwrap_err();

    assert!(
        matches!(
            error,
            Error::UnknownRequirement {
                module: "Catalog",
                required: "Missing"
            }
        ),
        "{error}"
    );
}

#[test]
fn self_requirement_is_a_cycle() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    let error = registry(&path, &[module("Catalog", 0, &["Catalog"])]).unwrap_err();

    match error {
        Error::RequirementCycle { cycle } => assert_eq!(cycle, "Catalog -> Catalog"),
        other => panic!("expected a cycle, got {other}"),
    }
}

#[test]
fn two_module_cycle_names_both_modules() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    let error = registry(
        &path,
        &[module("Alpha", 0, &["Beta"]), module("Beta", 1, &["Alpha"])],
    )
    .unwrap_err();

    match error {
        Error::RequirementCycle { cycle } => {
            assert_eq!(cycle, "Alpha -> Beta -> Alpha");
        }
        other => panic!("expected a cycle, got {other}"),
    }
}

#[test]
fn three_module_cycle_is_detected() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    let error = registry(
        &path,
        &[
            module("Alpha", 0, &["Beta"]),
            module("Beta", 1, &["Gamma"]),
            module("Gamma", 2, &["Alpha"]),
        ],
    )
    .unwrap_err();

    match error {
        Error::RequirementCycle { cycle } => {
            assert_eq!(cycle, "Alpha -> Beta -> Gamma -> Alpha");
        }
        other => panic!("expected a cycle, got {other}"),
    }
}

#[test]
fn diamond_requirements_are_not_a_cycle() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    let registry = registry(
        &path,
        &[
            module("Alpha", 0, &["Beta", "Gamma"]),
            module("Beta", 1, &["Delta"]),
            module("Gamma", 2, &["Delta"]),
            module("Delta", 3, &[]),
        ],
    )
    .unwrap();

    assert_eq!(registry.requirements("Alpha"), ["Beta", "Gamma"]);
    assert_eq!(registry.requirements("Beta"), ["Delta"]);
}

#[test]
fn requirements_match_case_insensitively() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    let registry = registry(
        &path,
        &[
            module("Catalog", 0, &["BILLING"]),
            module("Billing", 1, &[]),
        ],
    )
    .unwrap();

    assert_eq!(registry.requirements("catalog"), ["Billing"]);
}

#[test]
fn enabled_module_whose_requirement_is_disabled_fails_to_load() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Catalog":true,"Billing":false}"#).unwrap();
    let error = registry(
        &path,
        &[
            module("Catalog", 0, &["Billing"]),
            module("Billing", 1, &[]),
        ],
    )
    .unwrap_err();

    assert!(
        matches!(
            error,
            Error::UnmetRequirement {
                module: "Catalog",
                required: "Billing"
            }
        ),
        "{error}"
    );
}

#[test]
fn enabling_without_its_requirement_is_refused_and_leaves_the_file_alone() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, "{\n  \"Billing\": false\n}\n").unwrap();
    let registry = registry(
        &path,
        &[
            module("Catalog", 0, &["Billing"]),
            module("Billing", 1, &[]),
        ],
    )
    .unwrap();

    let error = registry.set_enabled("Catalog", true).unwrap_err();

    assert!(
        matches!(
            error,
            Error::UnmetRequirement {
                module: "Catalog",
                required: "Billing"
            }
        ),
        "{error}"
    );
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "{\n  \"Billing\": false\n}\n"
    );
    assert!(!registry.is_enabled("Catalog"));
}

#[test]
fn enabling_succeeds_once_the_requirement_is_enabled() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    let registry = registry(
        &path,
        &[
            module("Catalog", 0, &["Billing"]),
            module("Billing", 1, &[]),
        ],
    )
    .unwrap();

    registry.set_enabled("Billing", true).unwrap();
    registry.set_enabled("Catalog", true).unwrap();

    assert_eq!(registry.enabled_names(), ["Catalog", "Billing"]);
}

#[test]
fn disabling_a_required_module_is_refused() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Catalog":true,"Billing":true}"#).unwrap();
    let registry = registry(
        &path,
        &[
            module("Catalog", 0, &["Billing"]),
            module("Billing", 1, &[]),
        ],
    )
    .unwrap();

    let error = registry.set_enabled("Billing", false).unwrap_err();

    assert!(
        matches!(
            error,
            Error::RequiredByEnabledModule {
                module: "Billing",
                required_by: "Catalog"
            }
        ),
        "{error}"
    );
    assert!(registry.is_enabled("Billing"));
}

#[test]
fn disabling_is_allowed_once_the_requirer_is_disabled() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, r#"{"Catalog":true,"Billing":true}"#).unwrap();
    let registry = registry(
        &path,
        &[
            module("Catalog", 0, &["Billing"]),
            module("Billing", 1, &[]),
        ],
    )
    .unwrap();

    registry.set_enabled("Catalog", false).unwrap();
    registry.set_enabled("Billing", false).unwrap();

    assert!(registry.enabled_names().is_empty());
}

#[test]
fn in_memory_registry_keeps_state_without_a_file() {
    let modules = [
        module("Catalog", 0, &["Billing"]),
        module("Billing", 1, &[]),
    ];
    let registry = ModuleRegistry::in_memory(modules.to_vec(), &["Billing"]).unwrap();

    assert!(registry.path().is_none());
    assert!(registry.is_enabled("Billing"));
    assert!(!registry.is_enabled("Catalog"));

    registry.set_enabled("Catalog", true).unwrap();
    assert_eq!(registry.enabled_names(), ["Catalog", "Billing"]);
}

#[test]
fn in_memory_registry_rejects_an_unknown_enabled_name() {
    let error = ModuleRegistry::in_memory([module("Catalog", 0, &[])], &["Ghost"]).unwrap_err();

    assert!(
        matches!(error, Error::UnknownEnabledModule { ref name } if name == "Ghost"),
        "{error}"
    );
}
