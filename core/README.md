# laravel-rust-modules-core

Framework-independent core for [`laravel-rust-modules`](https://github.com/hadikhanian/laravel-rust-modules).

It provides:

- validated module names and deterministic priority ordering;
- case-insensitive `modules_statuses.json` loading and lookup;
- module requirements, with cycle detection and requirement-aware activation;
- preservation of unrelated status entries;
- atomic status writes;
- an in-memory registry for tests and tooling;
- `diagnose`, which reports every problem in a status file without failing;
- typed errors for broken JSON, duplicate modules, unknown enabled modules, unknown requirements, and cycles.

This crate has no dependency on `laravel-rust`. Use `laravel-rust-modules` for provider registration and console commands.
