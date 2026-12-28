# Proposal

## Why

Injecting process environment variables into every data context under `_ENV` reserves a key that users may legitimately need in their JSON input and silently replaces its value. Environment access should not require RTPL to modify user data or reserve any root-context name.

## What Changes

- **BREAKING**: Remove the implicit `_ENV` environment object. Each rendering context will contain only the values from its own JSON input, leaving an input `_ENV` key untouched.
- Add an `env` filter that reads the process environment using the filtered string as the variable name: `{{ "USER" | env }}`. Variable names may also come from template expressions.
- Support an optional `default` argument for missing variables: `{{ "DATE" | env(default="Unknown") }}`. A missing variable without a default will fail rendering, while a variable set to an empty string will return that empty string.
- Update environment-access examples and migration documentation from `_ENV` lookups to the `env` filter. Tera's existing `get_env` function remains available but is not the new RTPL-specific interface.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `template-rendering`: Independent rendering jobs will receive unmodified JSON root contexts, and named environment lookup will be provided through the `env` filter instead of an injected `_ENV` object.

## Impact

The change affects environment injection in `src/data.rs` and `src/main.rs`, filter registration and tests in `src/filters.rs`, renderer tests in `src/template.rs`, and process-level coverage in `tests/cli.rs`. The `template-rendering` specification, `README.md`, and `RELEASE_NOTES.md` require corresponding behavior and migration updates. No new dependency or CLI option is expected.
