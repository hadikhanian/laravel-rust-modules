## Summary

<!-- What changes, and why? -->

## Compatibility

<!-- Public API, semver, laravel-rust version, MSRV, or behavior changes. Write "none" when not applicable. -->

## Verification

<!-- Paste commands and actual results. Do not claim a gate you did not run. -->

- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] `cargo doc --workspace --no-deps`
- [ ] `cargo audit`
- [ ] `cargo deny check`
- [ ] New behavior includes failure-path tests
- [ ] No secrets, customer data, or internal URLs are included
