// Copyright (c) 2025 rtpl Contributors
// SPDX-License-Identifier: MIT
//
use anyhow::{bail, Context, Result};
use serde_json::Value;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{self, IsTerminal, Read};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy)]
enum DataSource<'a> {
    File(&'a Path),
    Stdin,
}

impl DataSource<'_> {
    fn description(self) -> String {
        match self {
            Self::File(path) => format!("file {}", path.display()),
            Self::Stdin => "stdin".to_string(),
        }
    }

    fn read_context(self) -> String {
        match self {
            Self::File(path) => format!("Failed to read JSON file: {}", path.display()),
            Self::Stdin => "Failed to read JSON from stdin".to_string(),
        }
    }

    fn parse_context(self) -> String {
        match self {
            Self::File(path) => format!("Failed to parse JSON from file: {}", path.display()),
            Self::Stdin => "Failed to parse JSON from stdin".to_string(),
        }
    }
}

pub fn load_data_inputs(data_files: &[PathBuf]) -> Result<Vec<Value>> {
    load_data_inputs_with_stdin(data_files, || {
        let stdin = io::stdin();
        (stdin.is_terminal(), stdin)
    })
}

fn load_data_inputs_with_stdin<R, F>(data_files: &[PathBuf], stdin: F) -> Result<Vec<Value>>
where
    R: Read,
    F: FnOnce() -> (bool, R),
{
    if !data_files.is_empty() {
        return data_files
            .iter()
            .map(|path| load_json_from_file(path))
            .collect();
    }

    let (stdin_is_terminal, reader) = stdin();
    if stdin_is_terminal {
        return Ok(vec![empty_object()]);
    }

    load_json_from_reader(reader, DataSource::Stdin, true).map(|value| vec![value])
}

fn load_json_from_file(file_path: &Path) -> Result<Value> {
    let source = DataSource::File(file_path);
    let file = fs::File::open(file_path).with_context(|| source.read_context())?;

    load_json_from_reader(file, source, false)
}

fn load_json_from_reader<R: Read>(
    mut reader: R,
    source: DataSource<'_>,
    empty_as_object: bool,
) -> Result<Value> {
    let mut content = String::new();
    reader
        .read_to_string(&mut content)
        .with_context(|| source.read_context())?;

    if empty_as_object && content.trim().is_empty() {
        return Ok(empty_object());
    }

    parse_json_object(&content, source)
}

fn parse_json_object(content: &str, source: DataSource<'_>) -> Result<Value> {
    let value: Value = serde_json::from_str(content).with_context(|| source.parse_context())?;

    if value.is_object() {
        return Ok(value);
    }

    bail!(
        "JSON data from {} must have an object at its root, found {}",
        source.description(),
        json_type(&value)
    )
}

fn json_type(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn empty_object() -> Value {
    Value::Object(serde_json::Map::new())
}

pub fn add_environment_to_context(context: &mut Value) {
    let env_vars: HashMap<String, Value> =
        env::vars().map(|(k, v)| (k, Value::String(v))).collect();

    if let Value::Object(ref mut map) = context {
        map.insert(
            "_ENV".to_string(),
            Value::Object(env_vars.into_iter().collect()),
        );
    }
}

/**
 * Unit tests
 */
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::io::Cursor;
    use std::path::Path;
    use tempfile::TempDir;

    fn write_data_file(directory: &Path, name: &str, content: &str) -> PathBuf {
        let path = directory.join(name);
        fs::write(&path, content).unwrap();
        path
    }

    fn load_piped_stdin(content: &str) -> Result<Vec<Value>> {
        load_data_inputs_with_stdin(&[], || (false, Cursor::new(content.as_bytes())))
    }

    struct PanicOnRead;

    impl Read for PanicOnRead {
        fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
            panic!("stdin must not be read")
        }
    }

    struct FailingReader;

    impl Read for FailingReader {
        fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("read failed"))
        }
    }

    #[test]
    fn loads_valid_file_objects_in_argument_order() {
        let directory = TempDir::new().unwrap();
        let first = write_data_file(directory.path(), "first.json", r#"{"order": 1}"#);
        let second = write_data_file(directory.path(), "second.json", r#"{"order": 2}"#);

        let inputs = load_data_inputs(&[second.clone(), first.clone()]).unwrap();

        assert_eq!(inputs, vec![json!({"order": 2}), json!({"order": 1})]);
    }

    #[test]
    fn loads_valid_stdin_object() {
        let inputs = load_piped_stdin(r#"{"name": "stdin"}"#).unwrap();

        assert_eq!(inputs, vec![json!({"name": "stdin"})]);
    }

    #[test]
    fn empty_or_whitespace_stdin_produces_one_empty_object() {
        for content in ["", " \n\t\r "] {
            let inputs = load_piped_stdin(content).unwrap();
            assert_eq!(inputs, vec![json!({})]);
        }
    }

    #[test]
    fn empty_or_whitespace_files_remain_invalid_json() {
        let directory = TempDir::new().unwrap();

        for (index, content) in ["", " \n\t\r "].into_iter().enumerate() {
            let path = write_data_file(directory.path(), &format!("empty-{index}.json"), content);
            let error = load_data_inputs(std::slice::from_ref(&path)).unwrap_err();
            let message = format!("{error:#}");

            assert!(
                message.contains("Failed to parse JSON from file"),
                "{message}"
            );
            assert!(message.contains(&path.display().to_string()), "{message}");
        }
    }

    #[test]
    fn invalid_file_json_reports_its_path() {
        let directory = TempDir::new().unwrap();
        let path = write_data_file(directory.path(), "invalid.json", "{not-json");

        let error = load_data_inputs(std::slice::from_ref(&path)).unwrap_err();
        let message = format!("{error:#}");

        assert!(
            message.contains("Failed to parse JSON from file"),
            "{message}"
        );
        assert!(message.contains(&path.display().to_string()), "{message}");
    }

    #[test]
    fn invalid_stdin_json_reports_stdin() {
        let error = load_piped_stdin("{not-json").unwrap_err();
        let message = format!("{error:#}");

        assert!(
            message.contains("Failed to parse JSON from stdin"),
            "{message}"
        );
    }

    #[test]
    fn rejects_non_object_file_roots_with_source_errors() {
        let directory = TempDir::new().unwrap();

        for (index, content) in ["[]", "42", "true", r#""text""#, "null"]
            .into_iter()
            .enumerate()
        {
            let path = write_data_file(directory.path(), &format!("root-{index}.json"), content);
            let error = load_data_inputs(std::slice::from_ref(&path)).unwrap_err();
            let message = format!("{error:#}");

            assert!(message.contains("object"), "{message}");
            assert!(message.contains(&path.display().to_string()), "{message}");
        }
    }

    #[test]
    fn rejects_non_object_stdin_roots_with_source_errors() {
        for content in ["[]", "42", "true", r#""text""#, "null"] {
            let error = load_piped_stdin(content).unwrap_err();
            let message = format!("{error:#}");

            assert!(message.contains("object"), "{message}");
            assert!(message.contains("stdin"), "{message}");
        }
    }

    #[test]
    fn interactive_stdin_produces_empty_object_without_reading() {
        let inputs = load_data_inputs_with_stdin(&[], || (true, PanicOnRead)).unwrap();

        assert_eq!(inputs, vec![json!({})]);
    }

    #[test]
    fn file_inputs_never_inspect_stdin() {
        let directory = TempDir::new().unwrap();
        let path = write_data_file(directory.path(), "data.json", r#"{"file": true}"#);

        let inputs = load_data_inputs_with_stdin(&[path], || -> (bool, io::Empty) {
            panic!("stdin must not be inspected when data files exist")
        })
        .unwrap();

        assert_eq!(inputs, vec![json!({"file": true})]);
    }

    #[test]
    fn file_read_errors_include_the_path() {
        let directory = TempDir::new().unwrap();
        let path = directory.path().join("missing.json");

        let error = load_data_inputs(std::slice::from_ref(&path)).unwrap_err();
        let message = format!("{error:#}");

        assert!(message.contains("Failed to read JSON file"), "{message}");
        assert!(message.contains(&path.display().to_string()), "{message}");
    }

    #[test]
    fn stdin_read_errors_identify_stdin() {
        let error = load_data_inputs_with_stdin(&[], || (false, FailingReader)).unwrap_err();
        let message = format!("{error:#}");

        assert!(
            message.contains("Failed to read JSON from stdin"),
            "{message}"
        );
        assert!(message.contains("read failed"), "{message}");
    }

    #[test]
    fn environment_replaces_data_environment_and_preserves_other_values() {
        let expected_environment = Value::Object(
            env::vars()
                .map(|(key, value)| (key, Value::String(value)))
                .collect(),
        );
        let mut context = json!({"preserved": true, "_ENV": {"from_data": true}});

        add_environment_to_context(&mut context);

        assert_eq!(context["preserved"], json!(true));
        assert_eq!(context["_ENV"], expected_environment);
    }

    #[test]
    fn environment_leaves_non_object_context_unchanged() {
        let mut context = json!(["unchanged"]);

        add_environment_to_context(&mut context);

        assert_eq!(context, json!(["unchanged"]));
    }
}
