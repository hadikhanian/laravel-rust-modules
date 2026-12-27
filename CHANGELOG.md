# Changelog

All notable changes to this project will be documented in this file.

The format is based on Keep a Changelog, and this project follows Semantic Versioning.

## [0.5.0] - 2026-12-27

### Changed

- Require `laravel-rust` 0.7. No source changes were needed: the controller compiles and passes its full suite against 0.7.0.

## [0.4.2] - 2026-12-23

### Changed

- Both crates set `homepage`, so the repository link appears as the Homepage on their crates.io pages. `laravel-rust-modules-core` is 0.2.1 for the same metadata change; no code changed.

## [0.4.1] - 2026-12-23

### Changed

- The README opens with what the package does instead of a disclaimer block.
- The crates.io description states the capability list, so the search result explains the package. `modular` joins the keywords.
- "Unofficial" is no longer in the description; the README keeps the provenance note about the package the idea came from.

## [0.4.0] - 2026-12-23

### Added

- Module requirements: `ModuleDefinition::requires(&[...])` and `ModuleMetadata::with_requires`. Unknown requirements and cycles fail at load, and a cycle is reported by path.
- Requirement-aware activation: `module:enable` refuses while a requirement is disabled, and `module:disable` refuses while another enabled module requires the module. A refused change leaves the status file untouched.
- `module:doctor [--path <file>] [--json]`: compares a status file with the compiled inventory and reports every problem instead of the first. Exits non-zero on an error-level finding, so it can gate a deploy or a CI step.
- `diagnose(path, inventory)` and the `Diagnosis`, `Finding`, and `Level` types in both crates, for checking a status file without starting the application.
- `module:list --json` and `--only=enabled|disabled`, and a `requires` column in the text output.
- `ModuleController::for_testing(inventory, &["Billing"])` and `ModuleRegistry::in_memory`: activation state in the process, no status file read or written.
- Stable finding codes for machine-readable reports.

### Changed

- `ModuleRegistry::path()` returns `Option<&Path>`, `None` for an in-memory registry.
- `ModuleController` implements `Debug`.
- `module:doctor` writes its whole report to stdout, including warnings, so output can be redirected; the exit code reports the failure.
- `laravel-rust-modules-core` is now 0.2.0: `ModuleRegistry::path` and four new `Error` variants are breaking changes.

### Compatibility

- Requires `laravel-rust` 0.5. Built and tested against 0.5.0.

## [0.3.0] - 2026-12-22

### Changed

- Require `laravel-rust` 0.5. No source changes were needed: the controller compiles and passes its full suite against 0.5.0.

## [0.2.0] - 2026-12-22

### Changed

- Require `laravel-rust` 0.4. No source changes were needed: the controller compiles and passes its full suite against 0.4.0, and the crate no longer resolves against 0.3.

## [0.1.0] - 2026-12-21

### Added

- Initial `laravel-rust-modules-core` registry with case-insensitive status lookup, priority ordering, validation, and atomic state writes.
- Initial `laravel-rust-modules` provider registration for enabled modules.
- `module:list`, `module:enable`, `module:disable`, and `module:seed` commands.
- Priority-ordered module seeder callbacks.
