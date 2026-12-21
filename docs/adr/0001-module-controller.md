# ADR 0001: Module controller architecture

- Status: accepted
- Date: 2026-12-21
- Scope: public, generic module control for Laravel for Rust applications
- License: MIT OR Apache-2.0

## Context

An application may compile several optional modules but enable only a subset per deployment. The module system must preserve deterministic provider ordering and allow operators to inspect and change the enabled set without introducing dynamic library loading.

The behavior is inspired by `nwidart/laravel-modules`, but this is not a PHP-to-Rust port. Rust modules are compiled crates. Runtime activation can only decide which already-compiled providers are registered.

## Decision

Use two crates:

- `laravel-rust-modules-core`: framework-independent metadata, status persistence, validation, and ordering. It has no `laravel-rust` dependency.
- `laravel-rust-modules`: integration with `laravel-rust` providers, service injection, and console commands.

Each module exports a `ModuleDefinition` containing a stable name, priority, and a function that registers its providers. The application passes the complete compiled inventory to `ModuleController::load`. The controller reads `modules_statuses.json`, validates it, sorts enabled modules by priority, and registers only their providers.

## Behavior

- A missing status file means every module is disabled.
- Status lookup and duplicate detection are case-insensitive; canonical module names come from definitions.
- Enabled modules are ordered by ascending priority. Ties preserve declaration order.
- An enabled status entry that does not match a compiled module is a startup error.
- Unknown disabled entries are preserved when the status file is rewritten.
- Malformed JSON is a startup error and is never overwritten.
- State writes are atomic.
- `module:list`, `module:enable`, and `module:disable` manage the status file.
- A module may attach a seeder callback. `module:seed` runs enabled seeders in priority order, while an explicit module name runs one enabled seeder.
- Provider contributions such as routes, configuration, events, jobs, schedules, and migrations remain normal `ServiceProvider` responsibilities.

## Non-goals

- Filesystem discovery of Rust crates.
- Dynamic loading of shared libraries.
- Runtime installation of Cargo dependencies.
- Generator commands equivalent to Nwidart's `module:make` suite.
- Runtime removal of already registered providers. Changes take effect after restart.

## Consequences

Cargo controls what is compiled. `modules_statuses.json` controls what is registered at boot. A disabled but compiled module still contributes binary size and dependencies; applications that need to exclude it must omit the crate from their composition or feature set.

Migrations are registered only by enabled providers, but `laravel-rust` executes all registered migrations in filename order. Module priority does not reorder migrations. A deterministic order across modules must be encoded in migration filenames.

Framework-discovered seeders registered with `with_seeders` are independent of this controller and follow framework discovery rules. Only seeders attached to `ModuleDefinition` participate in priority-ordered `module:seed` execution.

## Alternatives

- Single crate without a framework-independent core: simpler initially, but couples state parsing and validation to `laravel-rust` and weakens testability.
- Runtime shared-library plugins: rejected because of ABI instability, security, and deployment complexity.
- Automatic linker registration: deferred. An explicit inventory in the application composition root is transparent, deterministic, and easier to validate.
