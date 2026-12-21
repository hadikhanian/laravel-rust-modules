# laravel-rust-modules-core

Framework-independent core for [`laravel-rust-modules`](https://github.com/hadikhanian/laravel-rust-modules).

It provides:

- validated module names and deterministic priority ordering;
- case-insensitive `modules_statuses.json` loading and lookup;
- preservation of unrelated status entries;
- atomic status writes;
- typed errors for broken JSON, duplicate modules, and unknown enabled modules.

This crate has no dependency on `laravel-rust`. Use `laravel-rust-modules` for provider registration and console commands.
