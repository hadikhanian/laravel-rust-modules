# laravel-rust-modules

[![crates.io](https://img.shields.io/crates/v/laravel-rust-modules.svg)](https://crates.io/crates/laravel-rust-modules)
[![docs.rs](https://docs.rs/laravel-rust-modules/badge.svg)](https://docs.rs/laravel-rust-modules)

> Unofficial community package. Not affiliated with or endorsed by Laravel or the Laravel Rust project.

A small module controller for [Laravel for Rust](https://laravel.com/rust) applications.

Rust modules are compiled crates, not dynamically loaded plugins. This package controls which already-compiled module providers are registered at application boot and provides commands for managing the enabled set.

## Scope

- Explicit module inventory with stable names and priorities.
- Per-deployment `modules_statuses.json`.
- Priority-ordered provider registration.
- `module:list`, `module:enable`, `module:disable`, and `module:seed`.
- Seeder callbacks run for enabled modules in priority order, individually or as a group.
- Startup validation for duplicate modules, enabled modules not present in the compiled inventory, and malformed state files.
- Atomic, case-insensitive state persistence.

Not included:

- Filesystem discovery of modules.
- Dynamic loading.
- Installing Cargo dependencies at runtime.
- Scaffolding/generator commands.
- Reordering database migrations by module priority.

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
