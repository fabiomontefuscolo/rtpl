# Release Notes

## 0.3.0

RTPL 0.3.0 replaces inferred input modes with an explicit template argument and ordered, independent rendering jobs. This release contains breaking CLI changes.

### Breaking input changes

- `-t, --template <FILE>` is now required. RTPL reads templates only from the specified file; template input on stdin is no longer supported.
- `--stdin` and `--data-file` have been removed. Supply zero or more JSON data files as positional arguments instead.
- With positional data files, RTPL renders only those files and ignores stdin. Without data files, non-interactive stdin supplies one JSON input; empty or whitespace-only stdin becomes `{}`. An interactive invocation without data files renders once with `{}` without waiting for input.
- Every selected file or non-empty stdin input must have a JSON object at its root. Arrays, scalars, and `null` are rejected with a diagnostic identifying the input source.
- Each input is rendered independently with its own root context and `_ENV` environment object. Data files are not merged, and RTPL does not derive context variables from filenames.

### Batch and output behavior

- Data inputs are rendered in positional argument order. Shell-expanded wildcards are supported, but RTPL does not expand wildcards itself.
- Without `--output`, results are concatenated to stdout in input order with no added separators, newlines, or other bytes. Templates must provide any required delimiters or trailing newlines.
- `-o <FILE>` without a `{name}` placeholder writes the same exact concatenation to one combined file.
- An output pattern containing `{name}` writes one result per positional data file, replacing each placeholder with the input file's stem. For example, `-o 'rendered/{name}.conf'` maps `defaults.json` to `rendered/defaults.conf`.
- Pattern output requires at least one positional data file; it is rejected for every invocation without data files, including piped-stdin and interactive empty-data invocations. RTPL also rejects duplicate output paths, including collisions between equal file stems in different directories.
- Parent directories must already exist for combined and per-input outputs. RTPL does not create missing directories.

### Migration from 0.2.3

The following examples show the old 0.2.3 interface and its 0.3.0 replacement.

**Data file input — 0.2.3:**
```bash
rtpl --template config.j2 --data-file data.json --output result.txt
```

**Data file input — 0.3.0:**
```bash
rtpl -t config.j2 data.json -o result.txt
```

**JSON data from stdin — 0.2.3:**
```bash
rtpl --template config.j2 --stdin data < data.json
```

**JSON data from stdin — 0.3.0:**
```bash
rtpl -t config.j2 < data.json
```

**Template from stdin — 0.2.3:**
```bash
rtpl < config.j2 > result.txt
```

**Explicit template file — 0.3.0:**
```bash
rtpl -t config.j2 > result.txt
```

Users who need the previous interface can install the 0.2.3 binary. No data or state migration is required.

### Failure handling and output caveats

RTPL loads the template and every selected input, validates output routing, and renders the entire batch before emitting results. Argument, input, output-path validation, and rendering failures produce no rendered stdout and do not create, truncate, or modify output files. Diagnostics are written to stderr.

This no-partial-output guarantee ends when writing begins. Output I/O failures, including missing destination directories, may leave partial results or already-written files. RTPL does not provide transactional writes or rollback across output files.
