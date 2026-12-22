# Changelog

All notable changes to this project will be documented in this file.

The format is based on Keep a Changelog, and this project follows Semantic Versioning.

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
