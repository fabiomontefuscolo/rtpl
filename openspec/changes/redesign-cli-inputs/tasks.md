# Tasks

## 1. CLI and data input selection

- [ ] 1.1 Replace `StdinType` and stdin inference with required `-t/--template <FILE>`, optional `-o/--output`, and positional `Vec<PathBuf>` data files; add parser tests proving missing templates and legacy `--stdin`/`--data-file` are rejected with `cargo test cli::tests`.
- [ ] 1.2 Refactor data loading into file and reader-based helpers, add `std::io::IsTerminal` selection for no-file invocations, ignore stdin when files exist, and treat whitespace-only piped stdin as `{}`; verify valid, empty, invalid, interactive, and file-plus-stdin cases with `cargo test data::tests`.

## 2. Independent rendering and output routing

- [ ] 2.1 Refactor template handling to compile once and render each input with a fresh context and `_ENV`; add tests for context isolation, input order, environment access, and existing filters with `cargo test template::tests`.
- [ ] 2.2 Add output-routing helpers for stdout, combined files, and `{name}` patterns; precompute split paths and reject missing file inputs or collisions before writes, verifying exact concatenation, stem substitution, and collision failures with `cargo test output::tests`.
- [ ] 2.3 Update `main.rs` to load all inputs, render the complete batch before emitting results, and route combined or split output; add `tests/cli.rs` process tests for multiple files, piped/empty stdin, ignored stdin, stdout order, combined output, split output, stderr diagnostics, and no partial batch on failure with `cargo test --test cli`.

## 3. User documentation and release metadata

- [ ] 3.1 Rewrite README usage and parameter sections for the new CLI, document independent wildcard rendering, separator-free concatenation, output patterns, and migration from template-stdin/`--data-file` workflows; verify the revised examples using temporary template and JSON fixtures.
- [ ] 3.2 Update the package version to 0.2.0 in `Cargo.toml` and refresh `Cargo.lock`; verify the binary reports `rtpl 0.2.0` with `cargo run -- --version`.

## 4. Integration verification

- [ ] 4.1 Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, and `cargo test`, confirming all checks pass.
- [ ] 4.2 Smoke-test `rtpl --help`, a shell-expanded `*json` batch to stdout, and `-o 'rendered/{name}.conf'`; confirm help matches the README, stdout preserves shell-supplied order without inserted bytes, and each split output contains only its own data context.
