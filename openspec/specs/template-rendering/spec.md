# template-rendering Specification

## Purpose

Defines a predictable command-line rendering workflow in which one template is applied independently to file, stdin, or empty data contexts, with combined or per-input output.

## Requirements

### Requirement: Explicit template selection
The CLI SHALL require `-t, --template <FILE>` and SHALL read the template only from the specified file.

#### Scenario: Template file supplied
- **WHEN** the user invokes `rtpl -t config.j2`
- **THEN** the CLI reads `config.j2` as the template and renders it once when no data input is present

#### Scenario: Template option omitted
- **WHEN** the user omits `--template`, including when template text is supplied on stdin
- **THEN** the CLI rejects the invocation and does not treat stdin as a template

### Requirement: Positional JSON data inputs
The CLI SHALL accept zero or more positional JSON data file paths alongside the required template option.

#### Scenario: Multiple data files supplied
- **WHEN** the user invokes `rtpl -t config.j2 defaults.json production.json`
- **THEN** the CLI accepts both files as ordered data inputs for the same template

#### Scenario: Legacy input options supplied
- **WHEN** the user supplies `--stdin` or `--data-file`
- **THEN** the CLI rejects the invocation as an invalid argument combination

### Requirement: Stdin is data only
When no positional data files are supplied, the CLI SHALL use non-interactive stdin as one JSON data input. Empty or whitespace-only stdin SHALL produce an empty data object.

#### Scenario: JSON piped through stdin
- **WHEN** the user pipes a JSON object to `rtpl -t config.j2` without positional data files
- **THEN** the CLI renders once using that object as the root data context

#### Scenario: Data files and piped stdin both present
- **WHEN** positional data files are supplied while stdin is also piped
- **THEN** the CLI ignores stdin and renders only the positional data files

#### Scenario: Empty piped stdin
- **WHEN** stdin is non-interactive but contains no non-whitespace characters
- **THEN** the CLI renders once with an empty data object instead of reporting a JSON parse error

#### Scenario: Interactive invocation without data
- **WHEN** the user invokes `rtpl -t config.j2` interactively without positional data files
- **THEN** the CLI renders once with an empty data object without waiting for JSON input

### Requirement: JSON object data roots
Every selected file or stdin data input SHALL contain a JSON object at its root. The CLI SHALL reject non-object JSON roots with an actionable diagnostic identifying the input source.

#### Scenario: Non-object JSON supplied
- **WHEN** a selected data file or non-empty stdin contains an array, scalar, or null as its root
- **THEN** the CLI rejects the data input and exits unsuccessfully

### Requirement: Independent rendering jobs
The CLI SHALL apply the selected template independently to every data input. Each job SHALL have only its own JSON values at the root context, without an injected environment object or other implicit values.

#### Scenario: Data files are not merged
- **WHEN** two data files contain different or overlapping keys
- **THEN** each file produces a separate rendering without values from the other file

#### Scenario: Environment is available to every job
- **WHEN** multiple data inputs are rendered with a template containing `{{ "USER" | env }}`
- **THEN** every rendering receives the current `USER` environment value independently of its JSON data

#### Scenario: Input environment keys are preserved
- **WHEN** a data input contains an `_ENV` key and the template references it
- **THEN** the rendering receives the value supplied by that data input without replacement by process environment variables

### Requirement: Environment variable lookup
Templates SHALL use the `env` filter to retrieve a named process environment variable. The filtered value SHALL be a string containing the variable name, and the filter SHALL return the variable's exact string value.

#### Scenario: Dynamic environment variable name
- **WHEN** a template applies `env` to a string value obtained from its data context
- **THEN** the filter retrieves the environment variable identified by that string

#### Scenario: Non-string environment variable name
- **WHEN** a template applies `env` to a non-string value
- **THEN** rendering fails with a diagnostic identifying the invalid filter input

### Requirement: Missing environment variable handling
The `env` filter SHALL accept an optional `default` argument used only when the variable is absent. It SHALL fail rendering when an absent variable has no default and SHALL NOT treat an existing empty value as absent.

#### Scenario: Missing variable with default
- **WHEN** the named environment variable is absent and the filter supplies `default="Unknown"`
- **THEN** the filter returns `"Unknown"`

#### Scenario: Missing variable without default
- **WHEN** the named environment variable is absent and no default is supplied
- **THEN** rendering fails with a diagnostic identifying the missing variable

#### Scenario: Existing variable with empty value
- **WHEN** the named environment variable exists with an empty value and a default is supplied
- **THEN** the filter returns the empty string instead of the default

### Requirement: Combined standard output
Without `--output`, the CLI SHALL write all rendered results to stdout in data-input order and SHALL NOT insert separators or additional newlines.

#### Scenario: Multiple results written to stdout
- **WHEN** multiple data files are rendered without `--output`
- **THEN** stdout contains the exact rendered contents concatenated in the supplied file order

#### Scenario: Errors separated from rendered output
- **WHEN** the CLI reports an argument, input, or rendering error
- **THEN** diagnostics are written to stderr rather than inserted into the rendered stdout stream

### Requirement: Combined output file
When `--output <FILE>` contains no `{name}` placeholder, the CLI SHALL write the concatenation of all rendered results to that single file in data-input order without adding separators.

#### Scenario: Multiple results share an output file
- **WHEN** the user invokes `rtpl -t config.j2 first.json second.json -o combined.conf`
- **THEN** `combined.conf` contains the rendering for `first.json` followed immediately by the rendering for `second.json`

### Requirement: Per-input output patterns
When `--output` contains `{name}`, the CLI SHALL write one output per positional data file, replacing `{name}` with the file stem. The CLI SHALL reject output-path collisions before writing files.

#### Scenario: Wildcard inputs produce separate files
- **GIVEN** the `rendered` directory exists
- **WHEN** the user invokes `rtpl -t config.j2 defaults.json production.json -o 'rendered/{name}.conf'`
- **THEN** the CLI writes the independent results to `rendered/defaults.conf` and `rendered/production.conf`

#### Scenario: Different inputs map to the same output
- **WHEN** two positional data files have the same file stem and the output pattern maps them to the same path
- **THEN** the CLI rejects the invocation before writing any output file

#### Scenario: Pattern lacks a named data input
- **WHEN** the output contains `{name}` but no positional data file is supplied
- **THEN** the CLI rejects the invocation and explains that `{name}` requires file-based data inputs

### Requirement: Invalid data input handling
The CLI SHALL report unreadable files, invalid JSON, and template rendering failures with a non-zero exit status and actionable diagnostics on stderr. Before emitting rendered output, the CLI SHALL load the template and every selected data input, validate output paths, and render every job. A failure in these stages SHALL NOT produce rendered stdout or create, truncate, or modify output files. This guarantee does not apply to output I/O failures after writing begins.

#### Scenario: Invalid JSON data file
- **WHEN** a positional data file does not contain valid JSON
- **THEN** the CLI identifies the failing data file and exits unsuccessfully

#### Scenario: Stdin contains invalid JSON
- **WHEN** non-empty stdin is selected as data but does not contain valid JSON
- **THEN** the CLI reports that stdin data could not be parsed and exits unsuccessfully

#### Scenario: Rendering fails before output
- **GIVEN** a batch whose first job can render successfully
- **WHEN** a later job fails during rendering
- **THEN** the CLI writes no rendered stdout and does not create, truncate, or modify any output file
