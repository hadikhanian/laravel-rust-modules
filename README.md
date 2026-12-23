# laravel-rust-modules

[![CI](https://github.com/hadikhanian/laravel-rust-modules/actions/workflows/ci.yml/badge.svg)](https://github.com/hadikhanian/laravel-rust-modules/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/laravel-rust-modules.svg)](https://crates.io/crates/laravel-rust-modules)
[![docs.rs](https://docs.rs/laravel-rust-modules/badge.svg)](https://docs.rs/laravel-rust-modules)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![MSRV](https://img.shields.io/badge/MSRV-1.99-blue.svg)](https://github.com/hadikhanian/laravel-rust-modules/blob/main/Cargo.toml)

[فارسی](https://github.com/hadikhanian/laravel-rust-modules/blob/main/README.fa.md)

> Unofficial community package. Not affiliated with or endorsed by Laravel or the Laravel Rust project.

A small module controller for [Laravel for Rust](https://laravel.com/rust) applications.

Rust modules are compiled crates, not dynamically loaded plugins. This package controls which already-compiled module providers are registered at application boot, validates the module inventory and its requirements, and provides commands for managing the enabled set.

This is an original Rust implementation designed around Laravel for Rust's `ServiceProvider` lifecycle. The general idea of runtime module activation is inspired by [`nwidart/laravel-modules`](https://github.com/nwidart/laravel-modules); no code was copied or translated from it, and there is no affiliation or endorsement.

## Install

```bash
cargo add laravel-rust-modules
```

## Capabilities

| Capability | Status | Notes |
|---|---|---|
| Explicit compiled module inventory | Supported | Each module exposes a `ModuleDefinition` |
| Per-deployment activation | Supported | `modules_statuses.json` |
| Missing status means disabled | Supported | Matches Nwidart's default-off behavior |
| Case-insensitive module lookup | Supported | Canonical names come from definitions |
| Priority-ordered provider registration | Supported | Lower priority registers first; ties keep declaration order |
| Module requirements | Supported | `.requires(&[...])`, checked for unknown names and cycles |
| Requirement-aware activation | Supported | Enabling or disabling in the wrong order is refused |
| Duplicate module validation | Supported | Case-insensitive duplicate names fail startup |
| Unknown enabled module validation | Supported | Enabled but uncompiled modules fail startup |
| Malformed status file protection | Supported | Startup fails and the file is not overwritten |
| Atomic status writes | Supported | Tempfile plus rename |
| Module commands | Supported | `module:list`, `module:doctor`, `module:enable`, `module:disable`, `module:seed` |
| Machine-readable inventory | Supported | `module:list --json`, `--only=enabled\|disabled` |
| Offline configuration check | Supported | `module:doctor [--path <file>] [--json]` |
| In-memory controller for tests | Supported | `ModuleController::for_testing` |
| Priority-ordered module seeders | Supported | `module:seed [name]` |
| Routes, config, events, jobs, schedules, migrations | Supported through `ServiceProvider` | The controller gates provider registration; contributions remain normal framework packages |
| Enabled-module export for shared props | Supported | `ModuleController::enabled_names` |
| Filesystem module discovery | Not supported | Rust modules are compiled crates |
| Dynamic library loading | Not supported | Deliberate security and ABI boundary |
| Runtime Cargo installation | Not supported | Dependencies resolve at compile time |
| Scaffolding/generator command suite | Not supported | A module is a crate: `cargo new`, then add a definition |
| View, translation, and asset registration | Not supported | The framework and the module's own provider own these |
| Priority-ordered migrations | Not supported | `laravel-rust` runs migrations by filename order |
| Activation without restart | Not supported | Provider changes take effect on the next boot |

## Scope: what this package leaves to the framework

A module system can be built in one of two shapes, and the choice decides how much the package has to maintain.

**Own the application surface.** The module definition registers the module's routes, views, translations, public assets, configuration sections, and migrations, and the package ships generators that write those files. This is convenient on the first day: one command produces a slice that runs. The price is a second registration layer between the application and the framework, and that layer has to be revised every time the framework's route, view, translation, configuration, or migration API changes. On a framework that publishes a minor release every week or so, that layer is the whole maintenance budget of the package, and a minor bump turns into an audit.

**Gate the framework's own registration.** A module is an ordinary crate with an ordinary `ServiceProvider`. The controller decides which providers run, and everything a module contributes keeps using the API the framework documents for it. This package is this shape, deliberately:

- nothing here re-implements routing, view lookup, translation, configuration, or migration;
- the only framework types this crate names are `Providers` and `ServiceProvider`, so a release that reshapes routes, views, translations, or configuration cannot break the module layer, because the module layer never touches them;
- what a disabled module contributes is defined by the framework itself: its provider does not run, so its routes, middleware, migrations, and commands do not exist. There is no second set of rules to keep in step;
- an upgrade is a version bump and a test run, not a review of a registration layer.

The cost is honest and worth stating: there is no `module:make`, no per-module view namespace issued by this package, no module-owned configuration section, and no `module:migrate` family with rollback functions. Modules write those with the framework's own API. In return the controller keeps its promise narrow and exact: it decides which compiled modules run, refuses a decision that cannot work, and can explain the decision offline before anything is deployed.

## Compatibility

| Item | Supported range | Evidence |
|---|---|---|
| `laravel-rust` | see `Cargo.toml` | Built and tested against the version in the manifest |
| Rust | MSRV `1.99` | Tested with `1.100.1` |
| Operating system | Linux x86_64 | Current local verification platform |
| API stability | `0.4.x` | Pre-1.0; follow semver and release notes |

Framework versions are not repeated here on purpose: the manifest is the single source of truth, so a release cannot leave the README quoting a stale range.

The architecture decision is in [`docs/adr/0001-module-controller.md`](https://github.com/hadikhanian/laravel-rust-modules/blob/main/docs/adr/0001-module-controller.md); requirements, diagnosis, and the in-memory controller are recorded in [`docs/adr/0002-module-requirements.md`](https://github.com/hadikhanian/laravel-rust-modules/blob/main/docs/adr/0002-module-requirements.md).

## Crates

- [`laravel-rust-modules`](https://crates.io/crates/laravel-rust-modules) — [`laravel-rust`](https://crates.io/crates/laravel-rust) integration. [API documentation](https://docs.rs/laravel-rust-modules).
- [`laravel-rust-modules-core`](https://crates.io/crates/laravel-rust-modules-core) — framework-independent state, requirements, and diagnosis. [API documentation](https://docs.rs/laravel-rust-modules-core).

## Cargo dependencies

Dependencies declared in a module crate's `Cargo.toml` are resolved when the application is compiled. Enabling or disabling a module at runtime does not add or remove dependencies from the binary.

To exclude a module and its dependencies from a particular application, omit the crate from that application's dependencies or feature set.

## Status file

```json
{
    "Catalog": true,
    "Billing": false
}
```

A missing entry means the module is disabled. An enabled entry that has no matching compiled module fails startup.

## Usage

```rust
use laravel::Application;
use laravel_rust_modules::{
    ModuleController, ModuleDefinition, ModuleServiceProvider,
};

fn register_billing(providers: &mut laravel::foundation::Providers) {
    // providers.add(billing::ServiceProvider);
}

fn register_catalog(providers: &mut laravel::foundation::Providers) {
    // providers.add(catalog::ServiceProvider);
}

fn seed_catalog() -> laravel_rust_modules::SeederFuture {
    Box::pin(async {
        // Seed catalog data in a transaction owned by the module.
        Ok(())
    })
}

let modules = ModuleController::load(
    "modules_statuses.json",
    [
        ModuleDefinition::new("Billing", 10, register_billing),
        ModuleDefinition::new("Catalog", 20, register_catalog)
            .requires(&["Billing"])
            .with_seeder(seed_catalog),
    ],
)?;
let services = modules.clone();

Application::configure()
    .with_providers(move |providers| {
        modules.register_enabled(providers);
        providers.add(ModuleServiceProvider::new(services));
    })
    .create();
```

## Module requirements

A module can declare the modules that must be compiled and enabled for it to run:

```rust
ModuleDefinition::new("Checkout", 30, register_checkout)
    .requires(&["Billing", "Catalog"])
```

Requirements are checked when the controller loads, so a broken graph never reaches a request:

- a requirement that is not compiled into the application fails startup, naming both modules;
- a requirement cycle fails startup and names the cycle, for example `Alpha -> Beta -> Alpha`;
- an enabled module whose requirement is disabled fails startup.

Activation follows the same graph. `module:enable` refuses while a requirement is disabled, and `module:disable` refuses while another enabled module requires it. Disable in reverse order: dependents first, then the module they need.

Names match case-insensitively, a module cannot require itself, and a diamond requirement is not a cycle.

## Commands

```text
module:list [--json] [--only=enabled|disabled]
module:doctor [--path <file>] [--json]
module:enable <name>
module:disable <name>
module:seed [name]
```

`module:list` prints one line per compiled module with its priority, state, and requirements. `--json` prints the same inventory as an array of objects with `name`, `priority`, `enabled`, and `requires`.

`module:seed` without a name runs every enabled module's seeder in priority order. A named run requires the module to be enabled.

## Diagnosis

`module:doctor` compares a status file with the compiled inventory and reports every problem instead of stopping at the first. It exits non-zero when there is an error-level finding, which makes it usable as a deploy gate or a CI step.

```text
error   [requirement-disabled] `Catalog` is enabled but its requirement `Billing` is disabled
warning [stale-status-entry] `Retired` is listed as disabled but no such module is compiled; the entry can be removed
1 error(s), 1 warning(s) in `modules_statuses.json`.
```

`--path` checks a file produced somewhere else, such as a target environment's status file before a deploy, against the inventory compiled into the binary. `--json` emits `path`, `ok`, `errors`, `warnings`, and `findings`.

The same check is available as a library function, so it can run from a test or a release script without starting the application:

```rust
let report = laravel_rust_modules::diagnose("modules_statuses.json", inventory);

if !report.is_ok() {
    for finding in report.findings() {
        eprintln!(
            "{} [{}] {}",
            finding.level().as_str(),
            finding.code(),
            finding.message()
        );
    }
}
```

Findings carry stable codes: `status-file-missing`, `status-file-unreadable`, `status-file-invalid`, `invalid-module-name`, `duplicate-module-name`, `unknown-requirement`, `requirement-cycle`, `unknown-enabled-module`, `stale-status-entry`, `requirement-disabled`.

## Testing

`ModuleController::for_testing` keeps activation state in memory, so a test needs no temporary directory and cannot leak state between runs:

```rust
let modules = ModuleController::for_testing(
    [
        ModuleDefinition::new("Billing", 10, register_billing),
        ModuleDefinition::new("Catalog", 20, register_catalog).requires(&["Billing"]),
    ],
    &["Billing"],
)?;
```

Only the named modules start enabled. Requirements are still validated, and `set_enabled` still refuses an impossible order; the state simply never leaves the process.

## Seeders

A module attaches a seeder with `ModuleDefinition::with_seeder`. Seeders are function pointers returning a boxed future. Each seeder owns its transaction and idempotency behavior.

`module:seed` is separate from `laravel-rust`'s `db:seed` discovery. `priority` controls `module:seed` order, but it does not reorder seeders registered through the framework's `with_seeders` mechanism.

## Migrations

Providers from enabled modules can register migrations through the normal `laravel-rust` package API. Disabling a provider prevents its migrations from being registered, but does not remove existing tables.

`laravel-rust` runs all registered migrations in filename order. Module `priority` controls provider registration order, not migration order. Use sortable migration filenames when order across modules matters, and keep filenames unique across modules: two modules that ship the same migration filename are a silent ordering bug, and no command here can see it, because a compiled module has no runtime directory to read.

## Runtime changes

`module:enable` and `module:disable` update the status file. Restart the application for provider registration to change, and run the application's normal migration command after enabling modules that ship migrations.

## Project

- [Architecture decision](https://github.com/hadikhanian/laravel-rust-modules/blob/main/docs/adr/0001-module-controller.md)
- [Requirements and diagnosis decision](https://github.com/hadikhanian/laravel-rust-modules/blob/main/docs/adr/0002-module-requirements.md)
- [Changelog](https://github.com/hadikhanian/laravel-rust-modules/blob/main/CHANGELOG.md)
- [Contributing](https://github.com/hadikhanian/laravel-rust-modules/blob/main/CONTRIBUTING.md)
- [Security policy](https://github.com/hadikhanian/laravel-rust-modules/blob/main/SECURITY.md)
- [Release process](https://github.com/hadikhanian/laravel-rust-modules/blob/main/RELEASING.md)

## License

Licensed under either of [Apache License, Version 2.0](https://github.com/hadikhanian/laravel-rust-modules/blob/main/LICENSE-APACHE) or [MIT License](https://github.com/hadikhanian/laravel-rust-modules/blob/main/LICENSE-MIT), at your option.
