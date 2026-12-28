# Tasks

## 1. Environment filter

- [ ] 1.1 Add filter and renderer tests for literal and dynamic variable names, supplied defaults, missing-variable errors, empty values, and non-string input; use controlled test-specific environment names and confirm the new `env` cases fail before implementation with `cargo test env`.
- [ ] 1.2 Implement and register the `env` filter in `src/filters.rs`, update its module documentation, and verify the new cases plus existing filters pass with `cargo test env` and `cargo test filters::tests`.

## 2. Unmodified data contexts and migration

- [ ] 2.1 Add process-level coverage for environment lookup across multiple inputs, a JSON `_ENV` key preserved alongside filter lookup, and missing-variable failure without rendered output; use `Command::env` and `env_remove`, and confirm the `_ENV` preservation case fails before removing injection.
- [ ] 2.2 Remove `add_environment_to_context`, its invocation, obsolete tests, and unused imports from `src/main.rs` and `src/data.rs`; replace the old renderer environment-context test and verify the complete behavior suite passes with `cargo test`.
- [ ] 2.3 Update `README.md` and `RELEASE_NOTES.md` with the `env` filter, `_ENV` data-preservation behavior, breaking-change note, and before/after migration examples; verify the documented lookup and default examples against the CLI with controlled environment values.

## 3. Final verification

- [ ] 3.1 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --release`, resolving any failures so all final checks pass.
