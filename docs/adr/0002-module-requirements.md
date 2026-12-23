# ADR 0002: Module requirements, diagnosis, and the in-memory controller

- Status: accepted
- Date: 2026-12-23
- Scope: `laravel-rust-modules` 0.4.0 and `laravel-rust-modules-core` 0.2.0
- Supersedes: nothing; extends ADR 0001

## Context

ADR 0001 left three gaps that a real multi-module deployment runs into.

1. **No way to express a dependency.** A controller could report which modules were enabled but not that one module cannot work without another. An operator could enable the dependent module alone, get a boot with a provider whose requirements are absent, and find out at the first request.
2. **No way to inspect a status file without booting.** The loader is strict on purpose: a malformed file or an unknown enabled module stops startup. That is the right contract, but it leaves no path to check a file produced elsewhere, such as the status file of the environment being deployed to, before the deploy.
3. **Tests needed a filesystem.** Every test of activation behavior wrote a temporary status file, which put state on disk where a test could leak it.

A fourth question was raised by the ecosystem: should this package grow into a full module framework that registers routes, views, translations, configuration sections, and migrations on a module's behalf? The same framework publishes a minor release roughly weekly, so that layer would have to be revised on every framework release. ADR 0001 chose to gate the framework's own provider registration; this ADR keeps that decision and records why it is not revisited.

## Decision

### 1. Requirements are compile-time data, validated at load

`ModuleMetadata` carries `requires: &'static [&'static str]` and `ModuleDefinition::requires` sets it. On load the controller:

- resolves every requirement against the inventory case-insensitively and rejects an unknown one with both names;
- detects cycles with a depth-first search over the resolved edges and reports the cycle path (`Alpha -> Beta -> Alpha`);
- rejects a configuration where an enabled module's requirement is disabled.

`set_enabled` follows the same graph: enabling is refused while a requirement is disabled, and disabling is refused while an enabled module requires the module. Neither refusal touches the file.

The edges are resolved once into positions, so validation is linear in the number of declared requirements after the cycle check.

### 2. Diagnosis is a lenient function, not a stricter loader

`diagnose(path, inventory)` never fails. Every problem becomes a `Finding` with a `Level` (`Error` or `Warning`), a stable `code`, and a message. It reports the file problems the loader would reject (unreadable, malformed), inventory problems (invalid name, duplicate name, unknown requirement, cycle), and state problems (unknown enabled module, stale disabled entry, enabled module with a disabled requirement).

`module:doctor` prints that report and exits non-zero when an error-level finding exists. `--path` points it at a file other than the one the controller loaded, which is the deploy-time use: the inventory comes from the compiled binary, the file comes from the target environment. `--json` emits the report for CI.

`laravel-rust-modules-core` exposes the same function to callers that do not want the command.

### 3. The in-memory controller is a first-class entry point

`ModuleRegistry::in_memory(inventory, enabled)` and `ModuleController::for_testing(inventory, &["Billing"])` build a controller whose state lives in the process. No file is read, `set_enabled` writes nothing, and requirements are still enforced. `ModuleRegistry::path()` returns `Option<&Path>` to express this.

### 4. The package does not grow a registration layer

Rejected: owning route, view, translation, asset, configuration-section, and migration registration, plus generators. The cost is a second registration layer that must track every framework release, and it duplicates APIs the framework already documents. The controller's value is the decision, not a parallel implementation of the framework.

Also rejected: scanning module migration filenames in `module:doctor`. A compiled module has no runtime directory to read, and inventing a build-time path in the definition would add a filesystem concept to a crate whose only I/O is one JSON file. The README states the filename-uniqueness requirement instead of pretending to check it.

Also rejected: making `load` lenient and moving strictness into an explicit `validate()` call. Failing fast at boot is the contract; a diagnostic that requires a started application cannot diagnose a configuration that prevents startup.

## Consequences

- `laravel-rust-modules-core` 0.2.0 is a breaking release: `ModuleRegistry::path` returns `Option<&Path>`, and `Error` gains four variants.
- `module:enable` and `module:disable` can now fail for a reason other than an unknown name or an I/O error. Scripts that ignored the exit code must check it.
- Doctor output goes to stdout, including warnings, so the report can be redirected; the exit code carries the failure.
- Requirements are a declared graph, not a discovery mechanism: a module that forgets a requirement is still a module that forgets a requirement. The guarantee is that a declared requirement cannot be violated.
- A cycle in the graph fails startup instead of being resolved by priority, because priority cannot order a cycle.

## Validation

- 62 tests in the crate workspace: requirements (unknown, self, two- and three-module cycles, diamonds, case-insensitivity, enable and disable guards, file untouched on refusal), diagnosis (every finding code, counts, no panic on malformed input), commands (`--json`, `--only`, `--path`), and the in-memory controller.
- 10 integration tests against the real platform application and its compiled module crate: the platform's own status file diagnoses clean, the real inventory serializes, a deploy file naming an uncompiled module is rejected, both activation refusals hold, a cycle in the real inventory fails to load, and an in-memory controller boots the real module's route while a disabled one leaves it absent.
- The platform's own 14 tests pass unchanged against 0.4.0.
