# Design

## Context

See `proposal.md` for motivation and `specs/template-rendering/spec.md` for the behavior contract. The current binary has a single optional template path, an optional data-file path, and a `StdinType` state inferred by `load_defaults`. `main.rs` loads at most one template and one data value, renders once, and passes either a file or stdout to `write_output`.

The change crosses CLI parsing, input loading, rendering orchestration, and output routing. Existing filter behavior and Tera context conversion should remain unchanged.

## Goals / Non-Goals

**Goals:**

- Replace inferred stdin modes with a typed argument structure and explicit input selection.
- Represent every data input as an independent render job while preserving argument order.
- Support combined stdout/file output and prevalidated per-input output patterns.
- Keep input and path-expansion logic testable without adding runtime dependencies.

**Non-Goals:**

- Do not merge data files, create per-file context variables, or support inline JSON/template text.
- Do not add TOML or other data formats, change filters, or alter existing object-to-Tera context conversion.
- Do not expand wildcards inside RTPL; the shell supplies the resulting ordered file list.
- Do not implicitly create missing output directories.
- Do not provide transactional output across files or stdout; the no-partial-output guarantee ends when output writing begins.

## Decisions

### Use required options and positional paths in Clap

Replace `StdinType` and `load_defaults` with an `Args` structure containing a required `PathBuf` template, an optional output string, and `Vec<PathBuf>` data files. Clap therefore enforces the required template and rejects removed options before application logic runs.

Keep the output as a string because `{name}` is pattern syntax rather than part of a literal path. Use `PathBuf` for template and data paths so filesystem operations do not require string conversion.

### Select stdin only when there are no file inputs

Build an ordered list of input jobs from positional files. If that list is non-empty, never inspect stdin. Otherwise, use `std::io::IsTerminal` to distinguish an interactive terminal from piped or redirected stdin.

For non-interactive stdin, read it once. Return an empty JSON object for whitespace-only input; otherwise parse JSON with the existing stdin-specific error context. For interactive stdin, create one empty-data job without reading. This avoids blocking terminal users and avoids empty-stdin failures in CI.

Extract JSON parsing into reader-based helpers so file and stdin behavior can be unit-tested without replacing process-global stdin. Require an object root after parsing either source and reject arrays, scalars, and null with source-specific errors. Preserve source labels in errors so users can identify the failing file.

### Treat rendering as a batch of independent jobs

Load and compile the template once, then create one fresh object context per input. Add `_ENV` separately to every context and render jobs in vector order. No job receives another job's JSON value.

Reuse the compiled Tera template for all jobs rather than reparsing it for every file. Keep custom-filter registration in the renderer construction path so single- and multi-input behavior remains identical.

### Parse output routing once

Represent output as one of three modes: stdout, a combined file, or a per-input pattern. A literal `{name}` placeholder selects pattern mode; otherwise the path selects combined-file mode. Replace every `{name}` occurrence with the data file's `file_stem` value.

Pattern mode requires at least one positional file input, since stdin and empty input have no filename. Resolve all output paths before rendering and reject duplicates using their normalized lexical path strings. Do not access or create output files during this preflight.

For stdout and combined-file mode, concatenate the exact result strings without additional bytes. For pattern mode, pair each result with its precomputed path. Render the complete batch before writing any results so an input, output-path validation, or rendering error cannot leave a partial output batch. Output I/O failures may leave already-written results; transactional staging and rollback are outside this change. Buffering trades memory proportional to total rendered size for predictable pre-write failure behavior.

Retain `anyhow` context at each stage. Clap diagnostics and runtime errors naturally go to stderr, while the application writes only rendered content to stdout.

### Test through pure helpers and process-level smoke tests

Update existing unit tests for the new argument and loader shapes. Add focused tests for stdin content classification, non-object root rejection, per-input context isolation, concatenation without separators, `{name}` expansion, and collision detection.

Add integration tests using Cargo's binary path and `std::process::Command` for required-template validation, multiple positional files, piped stdin, combined output, split output into existing directories, and no output on pre-write failures. Use `tempfile` already present in dev-dependencies; no new test dependency is needed. Verify `rtpl --help` and `rtpl --version` as final smoke checks.

## Risks / Trade-offs

- [Existing scripts using template stdin or removed options will fail] → Document explicit before/after commands and release the breaking interface as 0.2.0.
- [Concatenated structured documents can be invalid without delimiters] → Preserve exact template output and document that templates must provide any desired separators or trailing newlines.
- [Different directories can contain identical file stems] → Resolve and reject duplicate output paths before writing.
- [Rendering an entire batch before output increases peak memory use] → Prefer predictable no-output behavior for pre-write failures in this small CLI; output I/O failures may still leave partial results. Revisit buffering only if large-batch usage demonstrates a need.
- [Terminal detection can differ across execution environments] → Treat empty non-interactive stdin as empty data and cover both reader classification and process-level pipe tests.

## Migration Plan

- Replace `rtpl --template config.j2 --data-file data.json` with `rtpl -t config.j2 data.json`.
- Replace `rtpl --template config.j2 --stdin data` with `rtpl -t config.j2 < data.json`.
- Replace template-stdin invocations such as `rtpl < config.j2` with a template file passed through `-t config.j2`.
- Update all README examples and release notes before publishing 0.2.0. Users needing the old interface can install the previous 0.1.0 binary; no data or state migration is required.
