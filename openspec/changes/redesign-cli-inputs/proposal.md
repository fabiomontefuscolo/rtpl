# Proposal

## Why

The current CLI makes stdin switch between template and data roles through `--stdin` and argument-based inference, which makes its behavior difficult to predict. Multiple data files also need a useful meaning that does not silently merge contexts or derive variable names from filenames.

## What Changes

- **BREAKING**: Require the template file through `-t, --template <FILE>`; stdin can no longer supply the template.
- **BREAKING**: Remove `--stdin` and `--data-file`, and accept zero or more positional JSON data files with object roots instead.
- Treat stdin as JSON data only and require object roots for both file and stdin input. When no positional data files are supplied, use piped stdin as one data input; an interactive invocation without data files renders once with empty data and environment variables.
- Render each data file independently with its own root context and the `_ENV` environment object. Do not merge data files or expose them under filename-derived variables.
- Without `--output`, concatenate rendered results to stdout in input order without adding separators or newlines.
- With `--output <FILE>`, write the combined results to one file. With an output pattern containing `{name}`, write one result per data input, substituting the input file stem for `{name}`.
- Reject ambiguous or unsafe output requests, including duplicate output paths and multi-input output options that would overwrite results. Require output directories to exist.
- Load, validate, and render the complete batch before emitting results. Pre-write failures produce no rendered output; output I/O failures may leave partial results.
- Update CLI help, README examples, tests, and package metadata for the redesigned 0.3.0 interface.

## Capabilities

### New Capabilities

- `template-rendering`: Defines template and data input selection, independent rendering of multiple data inputs, environment context, and combined or per-input output routing.

### Modified Capabilities

None; the repository has no existing capability specs.

## Impact

The change affects CLI parsing and validation in `src/cli.rs`, orchestration in `src/main.rs`, data and template loading in `src/data.rs` and `src/template.rs`, and output routing in a new `src/output.rs`. Unit tests and new process-level tests in `tests/cli.rs` cover the behavior, and user-facing examples in `README.md` are updated. `Cargo.toml`, `Cargo.lock`, and `PKGBUILD` will reflect the new package version, with 0.3.0 release notes documenting migration. No new third-party dependency is expected.
