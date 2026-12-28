# Design

## Context

See `proposal.md` for motivation and `specs/template-rendering/spec.md` for the behavior contract. `TemplateRenderer::new` already calls `register_filters`, so a new filter can be added without changing renderer construction. Currently `main.rs` calls `add_environment_to_context` for every input, and `data.rs` eagerly copies `std::env::vars()` into `_ENV`.

Tera 1.20.1 already provides `get_env(name=..., default=...)`; its lookup and default behavior is the model for the filter. Its built-in implementation is not publicly reusable, so RTPL needs a small filter implementation rather than direct delegation.

## Goals / Non-Goals

**Goals:**

- Keep environment lookup in the template layer and leave loaded JSON values untouched.
- Preserve the existing batch error guarantee when lookup fails.
- Test environment behavior without depending on the developer's actual environment.

**Non-Goals:**

- Do not add an `env` function, `_()` alias, whole-environment enumeration, or new dotenv-loading behavior.
- Do not remove Tera's built-in `get_env` function or change CLI arguments and output routing.
- Do not retain a compatibility injection under `_ENV`, which would preserve the key collision.

## Decisions

### Implement `env` in the existing filter module

Add a filter beside `tojson` in `src/filters.rs` and register it through `register_filters`. Accept the filtered value only when it is a string; otherwise return a Tera error describing the expected variable-name string. Use the filtered string directly, allowing both literal and context-derived names.

A filter provides the selected concise syntax, `{{ "USER" | env }}`. A function would require Tera's named-argument form, `env(name="USER")`; a macro would still need an underlying host lookup and add import or definition boilerplate.

### Mirror `get_env` lookup and default semantics

Call `std::env::var` at filter evaluation time. Return a JSON string for a successful lookup, including an empty value. On lookup failure, clone the supplied `default` value when present; otherwise return an error naming the variable. As with Tera's built-in, defaults are not restricted to strings.

This replaces eager per-job environment snapshots with on-demand lookup. RTPL does not mutate its own environment during rendering, so the timing difference is not significant for normal CLI operation, and it avoids constructing an environment map for templates that never use it.

### Remove injection rather than renaming it

Delete `add_environment_to_context`, its tests, and its invocation and imports in `main.rs`. Pass each loaded JSON object directly to the existing renderer. This makes the root context exactly the selected input and allows `_ENV` to behave like any other user key.

Keeping `_ENV` as a fallback or renaming it to another reserved object would retain a data-integrity problem. Function and filter lookup does not occupy the JSON context namespace.

### Exercise environment behavior through controlled processes

Add focused filter and renderer coverage for registration, literal and dynamic names, defaults, empty values, non-string input, and missing-variable diagnostics. Use unique test-only variable names where unit tests must access process state.

Add process-level tests using `Command::env`, `Command::env_remove`, and a unique missing-variable name so the external environment is controlled without serializing the whole test suite. Include a regression template that reads both a JSON `_ENV` value and a different process variable through `env`. Verify a lookup failure retains the existing no-rendered-output guarantee.

## Risks / Trade-offs

- [Existing templates using `_ENV` will fail or read input data instead] → Document before-and-after filter syntax in the README and release notes and identify the change as breaking.
- [The filter cannot enumerate all environment variables] → Accept the named-lookup scope chosen for this change; users can supply enumerated values as JSON when needed.
- [Process-global environment mutation can make parallel tests flaky] → Prefer subprocess-scoped variables and unique names for any remaining unit-level environment setup.
- [A default can conceal a misspelled variable name] → Keep defaults explicit and fail missing lookups when no default is supplied.

## Migration Plan

Replace `{{ _ENV["USER"] }}` with `{{ "USER" | env }}` and `{{ _ENV["DATE"] | default(value="Unknown") }}` with `{{ "DATE" | env(default="Unknown") }}`. JSON data requires no migration; an `_ENV` key that was previously overwritten becomes visible unchanged.

There is no persistent state or deployment migration. Rolling back the code restores `_ENV` injection but also restores its collision behavior.
