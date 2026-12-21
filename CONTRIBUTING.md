# Contributing

## Development

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo doc --workspace --no-deps
```

## Rules

- Public API is semver-sensitive.
- New behavior needs tests, including failure paths.
- Do not add application-specific or vendor-specific logic.
- Do not introduce dynamic loading or filesystem module discovery.
- Keep the core crate independent of `laravel-rust`.
- Security-sensitive changes need a short threat and rollback note in the pull request.
- By contributing, you agree that your contribution is licensed under MIT OR Apache-2.0.
