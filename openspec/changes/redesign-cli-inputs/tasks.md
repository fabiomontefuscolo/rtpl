# Tasks

## 1. CLI and data input selection

- [x] 1.1 Replace `StdinType` and stdin inference with required `-t/--template <FILE>`, optional `-o/--output`, and positional `Vec<PathBuf>` data files; add parser tests proving missing templates and legacy `--stdin`/`--data-file` are rejected with `cargo test cli::tests`.
- [x] 1.2 Refactor data loading into file and reader-based helpers, add `std::io::IsTerminal` selection for no-file invocations, ignore stdin when files exist, treat whitespace-only piped stdin as `{}`, and reject non-object JSON roots from files or stdin; verify valid object, empty, invalid, non-object, interactive, and file-plus-stdin cases with `cargo test data::tests`.

## 2. Independent rendering and output routing

- [x] 2.1 Refactor template handling to compile once and render each input with a fresh context and `_ENV`; add tests for context isolation, input order, environment access, and existing filters with `cargo test template::tests`.
- [x] 2.2 Add output-routing helpers for stdout, combined files, and `{name}` patterns; precompute split paths and reject missing file inputs or collisions before writes, verifying exact concatenation, stem substitution, and collision failures with `cargo test output::tests`.
- [x] 2.3 Update `main.rs` to load all inputs, render the complete batch before emitting results, and route combined or split output; add `tests/cli.rs` process tests for multiple files, piped/empty stdin, ignored stdin, stdout order, combined output, split output into existing directories, stderr diagnostics, and no rendered output on input, path-validation, or rendering failure with `cargo test --test cli`.

## 3. User documentation and release metadata

- [x] 3.1 Rewrite README usage and parameter sections for the new CLI, document JSON object roots, independent wildcard rendering, separator-free concatenation, output patterns with existing directories, and migration from template-stdin/`--data-file` workflows; verify the revised examples using temporary template and JSON fixtures.
- [x] 3.2 Update the package version to 0.2.0 in `Cargo.toml` and refresh `Cargo.lock`; verify the binary reports `rtpl 0.2.0` with `cargo run -- --version`.
- [x] 3.3 Update `PKGBUILD` `pkgver` to 0.2.0 and prepare 0.2.0 release notes covering the breaking input changes and migration; verify the package metadata matches the Cargo version and the release notes match the README.

## 4. Integration verification

- [x] 4.1 Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, and `cargo test`, confirming all checks pass.
- [x] 4.2 Smoke-test `rtpl --help`, a shell-expanded `*json` batch to stdout, and, after creating `rendered/`, `-o 'rendered/{name}.conf'`; confirm help matches the README, stdout preserves shell-supplied order without inserted bytes, and each split output contains only its own data context.
