# laravel-rust-modules

[![CI](https://github.com/hadikhanian/laravel-rust-modules/actions/workflows/ci.yml/badge.svg)](https://github.com/hadikhanian/laravel-rust-modules/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/laravel-rust-modules.svg)](https://crates.io/crates/laravel-rust-modules)
[![docs.rs](https://docs.rs/laravel-rust-modules/badge.svg)](https://docs.rs/laravel-rust-modules)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![MSRV](https://img.shields.io/badge/MSRV-1.99-blue.svg)](https://github.com/hadikhanian/laravel-rust-modules/blob/main/Cargo.toml)

> Unofficial community package. Not affiliated with or endorsed by Laravel or the Laravel Rust project.

A small module controller for [Laravel for Rust](https://laravel.com/rust) applications.

Rust modules are compiled crates, not dynamically loaded plugins. This package controls which already-compiled module providers are registered at application boot and provides commands for managing the enabled set.

This is an original Rust implementation designed around Laravel for Rust's `ServiceProvider` lifecycle. The general idea of runtime module activation is inspired by [`nwidart/laravel-modules`](https://github.com/nwidart/laravel-modules); no PHP code was copied or translated, and there is no affiliation or endorsement.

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
| Duplicate module validation | Supported | Case-insensitive duplicate names fail startup |
| Unknown enabled module validation | Supported | Enabled but uncompiled modules fail startup |
| Malformed status file protection | Supported | Startup fails and the file is not overwritten |
| Atomic status writes | Supported | Tempfile plus rename |
| Module commands | Supported | `module:list`, `module:enable`, `module:disable` |
| Priority-ordered module seeders | Supported | `module:seed [name]` |
| Routes, config, events, jobs, schedules, migrations | Supported through `ServiceProvider` | The controller gates provider registration; contributions remain normal framework packages |
| Enabled-module export for shared props | Supported | `ModuleController::enabled_names` |
| Filesystem module discovery | Not supported | Rust modules are compiled crates |
| Dynamic library loading | Not supported | Deliberate security and ABI boundary |
| Runtime Cargo installation | Not supported | Dependencies resolve at compile time |
| Scaffolding/generator command suite | Not supported | Outside this controller's scope |
| Priority-ordered migrations | Not supported | `laravel-rust` runs migrations by filename order |
| Inter-module dependency resolution | Not supported | Not part of the 0.1 API |
| Activation without restart | Not supported | Provider changes take effect on the next boot |

## Compatibility

| Item | Supported range | Evidence |
|---|---|---|
| `laravel-rust` | `0.5.x` | Built and tested against `0.5.0` |
| Rust | MSRV `1.99` | Tested with `1.100.1` |
| Operating system | Linux x86_64 | Current local verification platform |
| API stability | `0.3.x` | Pre-1.0; follow semver and release notes |

The full architecture decision is in [`docs/adr/0001-module-controller.md`](https://github.com/hadikhanian/laravel-rust-modules/blob/main/docs/adr/0001-module-controller.md).

## Crates

- [`laravel-rust-modules`](https://crates.io/crates/laravel-rust-modules) — [`laravel-rust`](https://crates.io/crates/laravel-rust) integration. [API documentation](https://docs.rs/laravel-rust-modules).
- [`laravel-rust-modules-core`](https://crates.io/crates/laravel-rust-modules-core) — framework-independent state and registry. [API documentation](https://docs.rs/laravel-rust-modules-core).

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
    [ModuleDefinition::new("Catalog", 10, register_catalog).with_seeder(seed_catalog)],
)?;
let services = modules.clone();

Application::configure()
    .with_providers(move |providers| {
        modules.register_enabled(providers);
        providers.add(ModuleServiceProvider::new(services));
    })
    .create();
```

## Commands

```text
module:list
module:enable <name>
module:disable <name>
module:seed [name]
```

`module:seed` without a name runs every enabled module's seeder in priority order. A named run requires the module to be enabled.

## Seeders

A module attaches a seeder with `ModuleDefinition::with_seeder`. Seeders are function pointers returning a boxed future. Each seeder owns its transaction and idempotency behavior.

`module:seed` is separate from `laravel-rust`'s `db:seed` discovery. `priority` controls `module:seed` order, but it does not reorder seeders registered through the framework's `with_seeders` mechanism.

## Migrations

Providers from enabled modules can register migrations through the normal `laravel-rust` package API. Disabling a provider prevents its migrations from being registered, but does not remove existing tables.

`laravel-rust` runs all registered migrations in filename order. Module `priority` controls provider registration order, not migration order. Use sortable migration filenames when order across modules matters.

## Runtime changes

`module:enable` and `module:disable` update the status file. Restart the application for provider registration to change, and run the application's normal migration command after enabling modules that ship migrations.

## Project

- [Architecture decision](https://github.com/hadikhanian/laravel-rust-modules/blob/main/docs/adr/0001-module-controller.md)
- [Changelog](https://github.com/hadikhanian/laravel-rust-modules/blob/main/CHANGELOG.md)
- [Contributing](https://github.com/hadikhanian/laravel-rust-modules/blob/main/CONTRIBUTING.md)
- [Security policy](https://github.com/hadikhanian/laravel-rust-modules/blob/main/SECURITY.md)
- [Release process](https://github.com/hadikhanian/laravel-rust-modules/blob/main/RELEASING.md)

## License

Licensed under either of [Apache License, Version 2.0](https://github.com/hadikhanian/laravel-rust-modules/blob/main/LICENSE-APACHE) or [MIT License](https://github.com/hadikhanian/laravel-rust-modules/blob/main/LICENSE-MIT), at your option.
