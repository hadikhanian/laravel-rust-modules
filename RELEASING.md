# Releasing

The repository contains two crates that must be published in order:

1. `laravel-rust-modules-core`
2. `laravel-rust-modules`

The integration crate depends on the exact core version, so crates.io must have the core release before the integration package can be packaged and published.

## Preconditions

- Clean working tree on `main`.
- The version in both `Cargo.toml` files is the intended release version.
- `CHANGELOG.md` has an entry for that version.
- The repository is public.
- A valid crates.io token is stored through `cargo login`; never place it in the repository or CI files.
- Both crate names still resolve as available before the first release.

## Gates

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
cargo audit
cargo deny check
cargo package -p laravel-rust-modules-core
cargo publish -p laravel-rust-modules-core --dry-run
```

## Publish

```sh
cargo publish -p laravel-rust-modules-core
```

Wait until the published core version is visible on crates.io, then:

```sh
cargo publish -p laravel-rust-modules --dry-run
cargo publish -p laravel-rust-modules
```

After publication:

```sh
git tag v<version>
git push origin v<version>
git push gitlab v<version>
```

Create a GitHub release from the tag with the changelog entry. Crates.io versions are immutable; publish a new version for fixes.
