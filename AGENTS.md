# Laravel Rust Modules SDK

## Purpose

This repository is the public, generic module controller for Laravel for Rust applications. It is a library workspace, not a deployable application.

## Layout

- `src/` — `laravel-rust` integration: module definitions, provider, controller service, and console commands.
- `core/` — framework-independent module metadata, status persistence, validation, and priority ordering.
- `tests/` — framework integration and command tests.
- `docs/adr/` — architecture decisions.
- `README.md`, `SECURITY.md`, `CONTRIBUTING.md`, `CHANGELOG.md` — public project documentation.

## Commands

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
cargo audit
cargo deny check
```

## Rules

- The core crate must not depend on `laravel-rust`.
- Keep the public API small, typed, documented, and semver-sensitive.
- Every behavior change needs tests, including failure paths.
- Never add application-specific, vendor-specific, or BINA-specific code.
- Never add dynamic library loading or filesystem module discovery.
- Modules are compiled crates. Activation controls provider registration only.
- Priority controls provider and `module:seed` order. It does not reorder migrations.
- Module seeders own their transactions and idempotency.
- Do not weaken or skip quality gates.
- Keep license, MSRV, README, and changelog metadata current before a release.

## Release

The core crate is published before the integration crate because the integration crate depends on the published core version. Never publish or change crate visibility without explicit owner approval.
