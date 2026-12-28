# RTPL - Render Template

[![CI](https://github.com/fabiomontefuscolo/rtpl/actions/workflows/ci.yml/badge.svg)](https://github.com/fabiomontefuscolo/rtpl/actions/workflows/ci.yml)

A command-line tool for rendering Jinja2 templates with JSON data and environment variables. RTPL (Render Template) applies one template independently to each data input and writes the results to stdout or files.

## Purpose

RTPL simplifies the process of generating configuration files, documents, or any text-based output by:

- Rendering Jinja2 templates with context data
- Rendering ordered batches from JSON files or a single stdin input
- Providing access to environment variables within templates
- Outputting to files or stdout

## Installation

### Pre-built Binaries

Pre-built binaries for Linux (x86_64) and macOS (Apple Silicon) are available.

**Option 1: Download from GitHub Releases (Recommended)**

Official releases are available at: https://github.com/fabiomontefuscolo/rtpl/releases

```bash
# Download and extract (replace VERSION with the desired version)
curl -L https://github.com/fabiomontefuscolo/rtpl/releases/download/VERSION/rtpl-VERSION-linux-x86_64.tar.gz | tar -xz
# or for macOS
curl -L https://github.com/fabiomontefuscolo/rtpl/releases/download/VERSION/rtpl-VERSION-macos-aarch64.tar.gz | tar -xz

chmod +x rtpl
./rtpl --help
```

**Option 2: Development Builds**

Development builds from the `main` branch (with debug symbols) are available from [GitHub Actions artifacts](https://github.com/fabiomontefuscolo/rtpl/actions/workflows/ci.yml).

### From Source

1. Ensure you have Rust and Cargo installed (https://rustup.rs/)
2. Clone this repository
3. Build the project:

```bash
cargo build --release
```

4. The binary will be available at `target/release/rtpl`

## Usage

```text
rtpl --template <FILE> [--output <FILE>] [DATA_FILE]...
```

RTPL requires a template file and renders it once for each selected data input.

### Basic Usage

```bash
# Render one JSON data file
rtpl -t config.j2 data.json

# Render multiple files independently, in the supplied order
rtpl -t config.j2 defaults.json production.json

# Read one JSON object from stdin when no data files are supplied
rtpl -t config.j2 < data.json

# Write one output per input; the destination directory must already exist
mkdir -p rendered
rtpl -t config.j2 defaults.json production.json -o 'rendered/{name}.conf'
```

### Data Inputs

- **Template:** `-t, --template <FILE>` is required. RTPL reads the template only from this file.
- **Data files:** Zero or more positional paths supply JSON data. Each file is rendered independently with only its own values at the root context. Files are never merged, and no filename-derived or environment objects are added.
- **Standard input:** When no positional data files are supplied, non-interactive stdin is read as one JSON data input. Empty or whitespace-only stdin is treated as `{}`. An interactive invocation without data files renders once with `{}` without waiting for input. If any data files are supplied, stdin is ignored.
- **JSON roots:** Every selected file or non-empty stdin input must contain a JSON object at its root. Arrays, scalars, and `null` are rejected with an error identifying the input source.

The order of positional data files is the rendering and output order. Shell wildcards can select a batch; RTPL uses the expanded file list supplied by the shell and does not expand wildcards itself:

```bash
rtpl -t config.j2 *.json
```

### Output

- **Stdout:** Without `--output`, rendered results are concatenated to stdout in data-input order. RTPL adds no separators, newlines, or other bytes between results.
- **Combined file:** `-o combined.conf` writes the same exact concatenation to one file.
- **Per-input files:** An output containing `{name}`, such as `-o 'rendered/{name}.conf'`, writes one result per positional data file. Each `{name}` placeholder is replaced with the input file's stem, so `defaults.json` produces `rendered/defaults.conf` in this example. This mode requires at least one positional data file; it is rejected whenever no data files are supplied, including piped-stdin and interactive empty-data invocations.

Templates must provide any separators or trailing newlines needed between combined results. Output directories are not created automatically; create the parent directory before using either combined or per-input file output. RTPL rejects duplicate per-input output paths before writing, including collisions caused by equal file stems.

RTPL loads and validates all selected inputs, validates output paths, and renders the complete batch before writing anything. Argument, input, path-validation, and rendering failures therefore produce no rendered output or output-file changes. Diagnostics go to stderr. Once output writing starts, an I/O failure can leave partial results; writes are not transactional.

### Environment Variables

Environment variables are available to every rendering through the `env` filter. The filtered string is the variable name:

```jinja
Username: {{ "USER" | env }}
Home directory: {{ "HOME" | env }}
```

The variable name can also come from the data context:

```jinja
{{ variable_name | env }}
```

An optional `default` is used when the variable is absent:

```jinja
Date: {{ "DATE" | env(default="Unknown") }}
```

A missing variable without a default fails rendering. An existing variable set to an empty string returns that empty string rather than the default.

Render the template with empty data and the current environment:

```bash
rtpl -t environment.j2
```

RTPL does not inject environment variables into the data context. A JSON key named `_ENV` is preserved as ordinary input; for example, `{{ _ENV.USER }}` reads the JSON value, while `{{ "USER" | env }}` reads the process environment.

### Custom Filters

RTPL includes custom filters for environment lookup and Jinja2-compatible transformations:

#### `tojson`

Converts a value to JSON format. By default, produces compact JSON without whitespace. Use the `indent` parameter to pretty-print with indentation:

```bash
# Compact JSON (default)
echo '{"settings": {"host": "localhost", "port": 8080}}' \
| rtpl --template <(cat << 'EOF'
{
  "config": {{ settings | tojson }}
}
EOF
)
```

```bash
# Pretty-printed JSON with indentation
echo '{"settings": {"host": "localhost", "port": 8080}}' \
| rtpl --template <(cat << 'EOF'
Configuration:
{{ settings | tojson(indent=2) }}
EOF
)
```

**Example:**
```bash
echo '{"name": "app", "version": "1.0", "features": ["a", "b"]}' \
| rtpl --template <(cat << 'EOF'
Settings: {{ name | tojson }}
Details:
{{ features | tojson(indent=2) }}
EOF
)
```

## Examples

### Example 1: Generate a configuration file

**Template (config.j2):**
```
server {
    listen {{ port | default(value=80) }};
    server_name {{ server_name }};
    root {{ "HOME" | env }}/sites/{{ site_name }};
}
```

**Data (config.json):**
```json
{
  "port": 8080,
  "server_name": "example.com",
  "site_name": "my-website"
}
```

**Command:**
```bash
rtpl -t config.j2 config.json -o nginx.conf
```

### Example 2: Generate a report with environment variables and defaults

**Template (`report.j2`):**
```jinja
# System Report

Generated by: {{ "USER" | env }}
Date: {{ "DATE" | env(default="Unknown") }}

## System Information
- Hostname: {{ hostname | default(value="Unknown") }}
- Environment: {{ environment | default(value="development") }}
```

**Command:**
```bash
rtpl -t report.j2 > report.txt
```

With no data files or piped JSON, this interactive invocation uses an empty object, so the defaults supply `hostname` and `environment` while the `env` filter remains available.

## Parameters

- `-t, --template <FILE>`: Required template file. RTPL never reads a template from stdin.
- `[DATA_FILE]...`: Optional ordered JSON data files. Every file must have an object at its root. If omitted, RTPL selects stdin or empty data as described above.
- `-o, --output <FILE>`: Optional combined output file or per-input pattern containing `{name}`. If omitted, results are written to stdout.
- `-h, --help`: Print command help.
- `-V, --version`: Print the RTPL version.

## Migration from 0.2.3 to 0.3.0

Version 0.3.0 requires an explicit template file, replaces the old data-file option with positional paths, removes stdin mode selection, and replaces the `_ENV` environment object with the `env` filter. Update scripts and templates as follows.

### Data file input

**0.2.3 command (old interface):**
```bash
rtpl --template config.j2 --data-file data.json --output result.txt
```

**0.3.0 command:**
```bash
rtpl -t config.j2 data.json -o result.txt
```

### JSON data from stdin

**0.2.3 command (old interface):**
```bash
rtpl --template config.j2 --stdin data < data.json
```

**0.3.0 command:**
```bash
rtpl -t config.j2 < data.json
```

### Template formerly supplied on stdin

Save the template as a file and pass that file with `--template`.

**0.2.3 command (old interface):**
```bash
rtpl < config.j2 > result.txt
```

**0.3.0 command:**
```bash
rtpl -t config.j2 > result.txt
```

### Environment variable lookup

**Previous `_ENV` template:**
```jinja
Generated by: {{ _ENV["USER"] }}
Date: {{ _ENV["DATE"] | default(value="Unknown") }}
```

**Updated `env` filter template:**
```jinja
Generated by: {{ "USER" | env }}
Date: {{ "DATE" | env(default="Unknown") }}
```

JSON data needs no changes. An `_ENV` key is now preserved instead of being overwritten.

Users who need the previous interface can install the 0.2.3 binary. No data or state migration is required.

## Development

### Running Tests

```bash
cargo test
```

### Code Quality

The project uses `rustfmt` for code formatting and `clippy` for linting:

```bash
# Check formatting
cargo fmt --all -- --check

# Run clippy
cargo clippy --all-targets --all-features -- -D warnings
```

### CI/CD

The project uses GitHub Actions for continuous integration:

- **Code Quality**: Runs `rustfmt` and `clippy` checks
- **Tests**: Runs the full test suite
- **Builds**: Creates release binaries for:
  - Linux x86_64 (`x86_64-unknown-linux-gnu`)
  - macOS Apple Silicon (`aarch64-apple-darwin`)

All workflows run on pushes to `main` and on pull requests.

## Custom Filters

The following custom filters are available in addition to Tera's built-in filters:

- **`tojson`** - Converts a value to JSON format (compact by default, use `indent` parameter for pretty-printing)
- **`env`** - Retrieves an environment variable by name (use `default` for an optional fallback)

The `tojson` filter provides Jinja2-compatible JSON serialization, matching the behavior of Jinja2's `tojson` filter.

### Adding Custom Filters

Developers can easily add new custom filters to extend RTPL's functionality. All filters are organized in `src/filters.rs` for maintainability. See the module documentation in `src/filters.rs` for instructions on creating custom filters.

## Roadmap

- Add support for TOML files
- Add more Jinja2-compatible filters as needed

## Known Issues

- Tera throws error when variables are not found in the context (use `| default(value)` filter as workaround)
