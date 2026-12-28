// Copyright (c) 2025 rtpl Contributors
// SPDX-License-Identifier: MIT
//
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use tempfile::TempDir;

fn rtpl() -> Command {
    Command::new(env!("CARGO_BIN_EXE_rtpl"))
}

fn run(command: &mut Command, stdin: &str) -> Output {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn write_file(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, content).unwrap();
}

fn template(dir: &TempDir, content: &str) -> PathBuf {
    let path = dir.path().join("template.j2");
    write_file(&path, content);
    path
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

#[test]
fn required_template_is_enforced() {
    let output = run(&mut rtpl(), "template from stdin");

    assert!(!output.status.success());
    assert!(stdout(&output).is_empty());
    assert!(stderr(&output).contains("--template"));
}

#[test]
fn multiple_files_render_independently_in_argument_order() {
    let dir = TempDir::new().unwrap();
    let template = template(
        &dir,
        "{{ name }}|{{ first_only | default(value=\"\") }}|{{ second_only | default(value=\"\") }};", 
    );
    let first = dir.path().join("first.json");
    let second = dir.path().join("second.json");
    write_file(&first, r#"{"name":"first","first_only":"A"}"#);
    write_file(&second, r#"{"name":"second","second_only":"B"}"#);

    let output = run(
        rtpl().arg("-t").arg(&template).arg(&first).arg(&second),
        r#"{"name":"stdin"}"#,
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "first|A|;second||B;");
    assert!(stderr(&output).is_empty());
}

#[test]
fn env_filter_is_available_for_every_input() {
    let dir = TempDir::new().unwrap();
    let template = template(&dir, r#"{{ "RTPL_CLI_ENV_SHARED" | env }}:{{ name }};"#);
    let first = dir.path().join("first.json");
    let second = dir.path().join("second.json");
    write_file(&first, r#"{"name":"first"}"#);
    write_file(&second, r#"{"name":"second"}"#);

    let output = run(
        rtpl()
            .arg("-t")
            .arg(&template)
            .arg(&first)
            .arg(&second)
            .env("RTPL_CLI_ENV_SHARED", "shared"),
        "",
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "shared:first;shared:second;");
}

#[test]
fn json_env_key_is_preserved_alongside_process_lookup() {
    let dir = TempDir::new().unwrap();
    let template = template(&dir, r#"{{ _ENV.USER }}|{{ "USER" | env }}"#);
    let data = dir.path().join("data.json");
    write_file(&data, r#"{"_ENV":{"USER":"json-user"}}"#);

    let output = run(
        rtpl()
            .arg("-t")
            .arg(&template)
            .arg(&data)
            .env("USER", "process-user"),
        "",
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "json-user|process-user");
}

#[test]
fn missing_env_variable_prevents_all_rendered_output() {
    let dir = TempDir::new().unwrap();
    let template = template(&dir, "{{ variable_name | env }}");
    let first = dir.path().join("first.json");
    let second = dir.path().join("second.json");
    write_file(&first, r#"{"variable_name":"RTPL_CLI_ENV_PRESENT"}"#);
    write_file(&second, r#"{"variable_name":"RTPL_CLI_ENV_ABSENT"}"#);

    let output = run(
        rtpl()
            .arg("-t")
            .arg(&template)
            .arg(&first)
            .arg(&second)
            .env("RTPL_CLI_ENV_PRESENT", "present")
            .env_remove("RTPL_CLI_ENV_ABSENT"),
        "",
    );

    assert!(!output.status.success());
    assert!(stdout(&output).is_empty());
    assert!(stderr(&output).contains("RTPL_CLI_ENV_ABSENT"));
}

#[test]
fn piped_stdin_is_json_data() {
    let dir = TempDir::new().unwrap();
    let template = template(&dir, "Hello {{ name }}");

    let output = run(rtpl().arg("-t").arg(&template), r#"{"name":"stdin"}"#);

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "Hello stdin");
}

#[test]
fn whitespace_only_stdin_renders_empty_context() {
    let dir = TempDir::new().unwrap();
    let template = template(&dir, "rendered");

    let output = run(rtpl().arg("-t").arg(&template), " \n\t ");

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "rendered");
}

#[test]
fn files_ignore_piped_stdin() {
    let dir = TempDir::new().unwrap();
    let template = template(&dir, "{{ name }}");
    let data = dir.path().join("data.json");
    write_file(&data, r#"{"name":"file"}"#);

    let output = run(
        rtpl().arg("-t").arg(&template).arg(&data),
        r#"{"name":"stdin"}"#,
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "file");
}

#[test]
fn combined_output_file_concatenates_without_separators() {
    let dir = TempDir::new().unwrap();
    let template = template(&dir, "{{ value }}");
    let first = dir.path().join("first.json");
    let second = dir.path().join("second.json");
    let combined = dir.path().join("combined.txt");
    write_file(&first, r#"{"value":"first"}"#);
    write_file(&second, r#"{"value":"second"}"#);

    let output = run(
        rtpl()
            .arg("-t")
            .arg(&template)
            .arg(&first)
            .arg(&second)
            .arg("--output")
            .arg(&combined),
        "",
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).is_empty());
    assert_eq!(fs::read_to_string(combined).unwrap(), "firstsecond");
}

#[test]
fn split_output_uses_file_stems_and_isolates_results() {
    let dir = TempDir::new().unwrap();
    let template = template(&dir, "{{ name }}");
    let first = dir.path().join("first.json");
    let second = dir.path().join("second.json");
    let rendered = dir.path().join("rendered");
    write_file(&first, r#"{"name":"first"}"#);
    write_file(&second, r#"{"name":"second"}"#);
    fs::create_dir(&rendered).unwrap();

    let output = run(
        rtpl()
            .arg("-t")
            .arg(&template)
            .arg(&first)
            .arg(&second)
            .arg("-o")
            .arg(rendered.join("{name}.conf")),
        "",
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).is_empty());
    assert_eq!(
        fs::read_to_string(rendered.join("first.conf")).unwrap(),
        "first"
    );
    assert_eq!(
        fs::read_to_string(rendered.join("second.conf")).unwrap(),
        "second"
    );
}

#[test]
fn split_output_rejects_collisions_before_writing() {
    let dir = TempDir::new().unwrap();
    let template = template(&dir, "{{ name }}");
    let first = dir.path().join("one/shared.json");
    let second = dir.path().join("two/shared.json");
    let rendered = dir.path().join("rendered");
    write_file(&first, r#"{"name":"first"}"#);
    write_file(&second, r#"{"name":"second"}"#);
    fs::create_dir(&rendered).unwrap();

    let output = run(
        rtpl()
            .arg("-t")
            .arg(&template)
            .arg(&first)
            .arg(&second)
            .arg("-o")
            .arg(rendered.join("{name}.conf")),
        "",
    );

    assert!(!output.status.success());
    assert!(stdout(&output).is_empty());
    assert_eq!(fs::read_dir(rendered).unwrap().count(), 0);
}

#[test]
fn split_output_requires_positional_data_files() {
    let dir = TempDir::new().unwrap();
    let template = template(&dir, "rendered");
    let rendered = dir.path().join("rendered");
    fs::create_dir(&rendered).unwrap();

    let output = run(
        rtpl()
            .arg("-t")
            .arg(&template)
            .arg("-o")
            .arg(rendered.join("{name}.conf")),
        r#"{"name":"stdin"}"#,
    );

    assert!(!output.status.success());
    assert!(stdout(&output).is_empty());
    assert!(stderr(&output).contains("{name}"));
    assert_eq!(fs::read_dir(rendered).unwrap().count(), 0);
}

#[test]
fn invalid_second_input_does_not_modify_combined_output() {
    let dir = TempDir::new().unwrap();
    let template = template(&dir, "{{ name }}");
    let first = dir.path().join("first.json");
    let invalid = dir.path().join("invalid.json");
    let combined = dir.path().join("combined.txt");
    write_file(&first, r#"{"name":"first"}"#);
    write_file(&invalid, "not JSON");
    write_file(&combined, "original");

    let output = run(
        rtpl()
            .arg("-t")
            .arg(&template)
            .arg(&first)
            .arg(&invalid)
            .arg("-o")
            .arg(&combined),
        "",
    );

    assert!(!output.status.success());
    assert!(stdout(&output).is_empty());
    assert!(stderr(&output).contains("invalid.json"));
    assert_eq!(fs::read_to_string(combined).unwrap(), "original");
}

#[test]
fn rendering_failure_does_not_modify_combined_output() {
    let dir = TempDir::new().unwrap();
    let template = template(&dir, "{{ required }}");
    let first = dir.path().join("first.json");
    let second = dir.path().join("second.json");
    let combined = dir.path().join("combined.txt");
    write_file(&first, r#"{"required":"first"}"#);
    write_file(&second, "{}");
    write_file(&combined, "original");

    let output = run(
        rtpl()
            .arg("-t")
            .arg(&template)
            .arg(&first)
            .arg(&second)
            .arg("-o")
            .arg(&combined),
        "",
    );

    assert!(!output.status.success());
    assert!(stdout(&output).is_empty());
    assert!(stderr(&output).contains("second.json"));
    assert_eq!(fs::read_to_string(combined).unwrap(), "original");
}

#[test]
fn rendering_failure_does_not_create_split_outputs() {
    let dir = TempDir::new().unwrap();
    let template = template(&dir, "{{ required }}");
    let first = dir.path().join("first.json");
    let second = dir.path().join("second.json");
    let rendered = dir.path().join("rendered");
    write_file(&first, r#"{"required":"first"}"#);
    write_file(&second, "{}");
    fs::create_dir(&rendered).unwrap();

    let output = run(
        rtpl()
            .arg("-t")
            .arg(&template)
            .arg(&first)
            .arg(&second)
            .arg("-o")
            .arg(rendered.join("{name}.txt")),
        "",
    );

    assert!(!output.status.success());
    assert!(stdout(&output).is_empty());
    assert_eq!(fs::read_dir(rendered).unwrap().count(), 0);
}

#[test]
fn non_object_stdin_has_actionable_stderr() {
    let dir = TempDir::new().unwrap();
    let template = template(&dir, "rendered");

    let output = run(rtpl().arg("-t").arg(&template), "[1,2,3]");

    assert!(!output.status.success());
    assert!(stdout(&output).is_empty());
    assert!(stderr(&output).contains("stdin"));
}

#[test]
fn missing_output_directory_is_an_error() {
    let dir = TempDir::new().unwrap();
    let template = template(&dir, "rendered");
    let output_path = dir.path().join("missing/output.txt");

    let output = run(
        rtpl().arg("-t").arg(&template).arg("-o").arg(&output_path),
        "",
    );

    assert!(!output.status.success());
    assert!(stdout(&output).is_empty());
    assert!(!output_path.exists());
}
