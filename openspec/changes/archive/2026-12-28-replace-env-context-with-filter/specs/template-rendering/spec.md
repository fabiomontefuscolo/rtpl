# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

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
