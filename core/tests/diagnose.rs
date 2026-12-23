use std::fs;

use laravel_rust_modules_core::{Level, ModuleMetadata, diagnose};
use tempfile::TempDir;

fn module(name: &'static str, priority: i32, requires: &'static [&'static str]) -> ModuleMetadata {
    ModuleMetadata::new(name, priority).with_requires(requires)
}

fn statuses(directory: &TempDir, contents: &str) -> std::path::PathBuf {
    let path = directory.path().join("modules_statuses.json");
    fs::write(&path, contents).unwrap();

    path
}

fn codes(path: &std::path::Path, modules: Vec<ModuleMetadata>) -> Vec<&'static str> {
    diagnose(path, modules)
        .findings()
        .iter()
        .map(|finding| finding.code())
        .collect()
}

#[test]
fn a_consistent_configuration_has_no_findings() {
    let directory = TempDir::new().unwrap();
    let path = statuses(&directory, r#"{"Catalog":true,"Billing":true}"#);
    let report = diagnose(
        &path,
        [
            module("Catalog", 0, &["Billing"]),
            module("Billing", 1, &[]),
        ],
    );

    assert!(report.is_ok());
    assert_eq!(report.errors(), 0);
    assert_eq!(report.warnings(), 0);
    assert!(report.findings().is_empty());
    assert_eq!(report.path(), path);
}

#[test]
fn a_missing_status_file_is_a_warning() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("modules_statuses.json");
    let report = diagnose(&path, [module("Catalog", 0, &[])]);

    assert!(report.is_ok());
    assert_eq!(report.warnings(), 1);
    assert_eq!(report.findings()[0].code(), "status-file-missing");
    assert_eq!(report.findings()[0].level(), Level::Warning);
}

#[test]
fn malformed_json_is_an_error_and_not_a_panic() {
    let directory = TempDir::new().unwrap();
    let path = statuses(&directory, "{ not json");
    let report = diagnose(&path, [module("Catalog", 0, &[])]);

    assert!(!report.is_ok());
    assert_eq!(report.findings()[0].code(), "status-file-invalid");
    assert_eq!(report.findings()[0].level(), Level::Error);
}

#[test]
fn an_enabled_entry_without_a_module_is_an_error() {
    let directory = TempDir::new().unwrap();
    let path = statuses(&directory, r#"{"Ghost":true}"#);
    let report = diagnose(&path, [module("Catalog", 0, &[])]);

    assert_eq!(report.findings()[0].code(), "unknown-enabled-module");
    assert_eq!(report.findings()[0].level(), Level::Error);
}

#[test]
fn a_disabled_entry_without_a_module_is_a_warning() {
    let directory = TempDir::new().unwrap();
    let path = statuses(&directory, r#"{"Retired":false}"#);
    let report = diagnose(&path, [module("Catalog", 0, &[])]);

    assert!(report.is_ok());
    assert_eq!(report.findings()[0].code(), "stale-status-entry");
}

#[test]
fn duplicate_names_are_reported_once_per_extra_module() {
    let directory = TempDir::new().unwrap();
    let path = statuses(&directory, "{}");

    assert_eq!(
        codes(
            &path,
            vec![module("Catalog", 0, &[]), module("catalog", 1, &[])]
        ),
        ["duplicate-module-name"]
    );
}

#[test]
fn unknown_requirements_are_reported() {
    let directory = TempDir::new().unwrap();
    let path = statuses(&directory, "{}");

    assert_eq!(
        codes(&path, vec![module("Catalog", 0, &["Missing"])]),
        ["unknown-requirement"]
    );
}

#[test]
fn requirement_cycles_are_reported() {
    let directory = TempDir::new().unwrap();
    let path = statuses(&directory, "{}");
    let report = diagnose(
        &path,
        [module("Alpha", 0, &["Beta"]), module("Beta", 1, &["Alpha"])],
    );

    assert_eq!(report.errors(), 1);
    assert_eq!(report.findings()[0].code(), "requirement-cycle");
    assert!(
        report.findings()[0]
            .message()
            .contains("Alpha -> Beta -> Alpha")
    );
}

#[test]
fn an_enabled_module_with_a_disabled_requirement_is_reported() {
    let directory = TempDir::new().unwrap();
    let path = statuses(&directory, r#"{"Catalog":true,"Billing":false}"#);
    let report = diagnose(
        &path,
        [
            module("Catalog", 0, &["Billing"]),
            module("Billing", 1, &[]),
        ],
    );

    assert_eq!(report.errors(), 1);
    assert_eq!(report.findings()[0].code(), "requirement-disabled");
    assert!(report.findings()[0].message().contains("Billing"));
}

#[test]
fn every_problem_is_reported_instead_of_stopping_at_the_first() {
    let directory = TempDir::new().unwrap();
    let path = statuses(&directory, r#"{"Ghost":true,"Retired":false}"#);
    let report = diagnose(&path, [module("Catalog", 0, &["Missing"])]);

    let reported: Vec<_> = report
        .findings()
        .iter()
        .map(|finding| finding.code())
        .collect();

    assert_eq!(
        reported,
        [
            "unknown-requirement",
            "unknown-enabled-module",
            "stale-status-entry"
        ]
    );
    assert_eq!(report.errors(), 2);
    assert_eq!(report.warnings(), 1);
}
