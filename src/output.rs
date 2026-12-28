// Copyright (c) 2025 rtpl Contributors
// SPDX-License-Identifier: MIT
//
use anyhow::{bail, Context, Result};
use std::collections::HashSet;
use std::fs::File;
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};

#[derive(Debug, PartialEq, Eq)]
pub enum OutputPlan {
    Stdout,
    Combined(PathBuf),
    Split(Vec<PathBuf>),
}

pub fn plan_output(output: Option<&str>, data_files: &[PathBuf]) -> Result<OutputPlan> {
    let Some(pattern) = output else {
        return Ok(OutputPlan::Stdout);
    };

    if !pattern.contains("{name}") {
        return Ok(OutputPlan::Combined(PathBuf::from(pattern)));
    }

    if data_files.is_empty() {
        bail!("The {{name}} output pattern requires at least one positional data file");
    }

    let mut paths = Vec::with_capacity(data_files.len());
    let mut normalized_paths = HashSet::with_capacity(data_files.len());

    for data_file in data_files {
        let stem = data_file.file_stem().with_context(|| {
            format!(
                "Cannot expand output pattern '{pattern}': data file '{}' has no file stem",
                data_file.display()
            )
        })?;
        let stem = stem.to_str().with_context(|| {
            format!(
                "Cannot expand output pattern '{pattern}': data file '{}' has a non-UTF-8 file stem",
                data_file.display()
            )
        })?;
        let path = PathBuf::from(pattern.replace("{name}", stem));
        let normalized = normalize_lexically(&path);
        let collision_key = normalized.to_string_lossy().into_owned();

        if !normalized_paths.insert(collision_key) {
            bail!(
                "Output path collision at '{}': multiple data files map to the same normalized path; use unique file stems or a different {{name}} pattern",
                normalized.display()
            );
        }

        paths.push(path);
    }

    Ok(OutputPlan::Split(paths))
}

pub fn write_output(plan: &OutputPlan, results: &[String]) -> Result<()> {
    match plan {
        OutputPlan::Stdout => {
            let stdout = io::stdout();
            let mut stdout = stdout.lock();
            write_results(&mut stdout, results)
                .context("Failed to write rendered results to stdout")
        }
        OutputPlan::Combined(path) => write_file(path, results)
            .with_context(|| format!("Failed to write combined output file '{}'", path.display())),
        OutputPlan::Split(paths) => {
            if paths.len() != results.len() {
                bail!(
                    "Split output count mismatch: {} output paths but {} rendered results; each data input must have exactly one result",
                    paths.len(),
                    results.len()
                );
            }

            for (path, result) in paths.iter().zip(results) {
                write_file(path, std::slice::from_ref(result)).with_context(|| {
                    format!("Failed to write split output file '{}'", path.display())
                })?;
            }

            Ok(())
        }
    }
}

fn write_file(path: &Path, results: &[String]) -> io::Result<()> {
    write_results(File::create(path)?, results)
}

fn write_results<W: Write>(mut writer: W, results: &[String]) -> io::Result<()> {
    for result in results {
        writer.write_all(result.as_bytes())?;
    }
    writer.flush()
}

fn normalize_lexically(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();

    for component in path.components() {
        match component {
            Component::Prefix(_) | Component::RootDir | Component::Normal(_) => {
                normalized.push(component.as_os_str());
            }
            Component::CurDir => {}
            Component::ParentDir => match normalized.components().next_back() {
                Some(Component::Normal(_)) => {
                    normalized.pop();
                }
                Some(Component::RootDir) => {}
                _ => normalized.push(component.as_os_str()),
            },
        }
    }

    normalized
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn rendered(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn selects_stdout_when_output_is_absent() {
        assert_eq!(plan_output(None, &[]).unwrap(), OutputPlan::Stdout);
    }

    #[test]
    fn selects_combined_file_for_a_literal_output_path() {
        assert_eq!(
            plan_output(Some("combined.conf"), &[]).unwrap(),
            OutputPlan::Combined(PathBuf::from("combined.conf"))
        );
    }

    #[test]
    fn expands_every_placeholder_and_preserves_input_order() {
        let data_files = vec![
            PathBuf::from("inputs/zeta/alpha.data.json"),
            PathBuf::from("inputs/beta.json"),
        ];

        assert_eq!(
            plan_output(Some("rendered/{name}/{name}.conf"), &data_files).unwrap(),
            OutputPlan::Split(vec![
                PathBuf::from("rendered/alpha.data/alpha.data.conf"),
                PathBuf::from("rendered/beta/beta.conf"),
            ])
        );
    }

    #[test]
    fn writes_exact_concatenation_without_separators() {
        let mut bytes = Vec::new();

        write_results(&mut bytes, &rendered(&["first", "", "second\n", "third"])).unwrap();

        assert_eq!(bytes, b"firstsecond\nthird");
    }

    #[test]
    fn rejects_a_pattern_without_positional_data_files() {
        let error = plan_output(Some("rendered/{name}.conf"), &[]).unwrap_err();

        assert!(error.to_string().contains("{name}"));
        assert!(error.to_string().contains("positional data file"));
    }

    #[test]
    fn rejects_a_data_file_without_a_file_stem() {
        let error = plan_output(Some("{name}.conf"), &[PathBuf::from("/")]).unwrap_err();

        assert!(error.to_string().contains("file stem"));
        assert!(error.to_string().contains('/'));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_a_non_utf8_file_stem() {
        use std::ffi::OsString;
        use std::os::unix::ffi::OsStringExt;

        let data_file = PathBuf::from(OsString::from_vec(vec![b'n', b'a', b'm', b'e', 0xff]));
        let error = plan_output(Some("{name}.conf"), &[data_file]).unwrap_err();

        assert!(error.to_string().contains("non-UTF-8 file stem"));
    }

    #[test]
    fn rejects_collisions_for_equal_stems_in_different_directories_before_writing() {
        let temp = tempdir().unwrap();
        let data_files = vec![
            temp.path().join("first/shared.json"),
            temp.path().join("second/shared.json"),
        ];
        let output = temp
            .path()
            .join("rendered/{name}.conf")
            .to_str()
            .unwrap()
            .to_owned();
        let collision = temp.path().join("rendered/shared.conf");

        let error = plan_output(Some(&output), &data_files).unwrap_err();

        assert!(error.to_string().contains("collision"));
        assert!(error.to_string().contains("shared.conf"));
        assert!(!collision.exists());
    }

    #[test]
    fn normalizes_lexical_paths_without_touching_the_filesystem() {
        assert_eq!(
            normalize_lexically(Path::new("alpha/./beta/../gamma")),
            PathBuf::from("alpha/gamma")
        );
        assert_eq!(
            normalize_lexically(Path::new("../../alpha/../beta")),
            PathBuf::from("../../beta")
        );
        assert_eq!(
            normalize_lexically(Path::new("/../alpha/./beta")),
            PathBuf::from("/alpha/beta")
        );
    }

    #[test]
    fn writes_combined_results_to_one_file_exactly() {
        let temp = tempdir().unwrap();
        let output = temp.path().join("combined.conf");
        fs::write(&output, "old contents that must be truncated").unwrap();

        write_output(
            &OutputPlan::Combined(output.clone()),
            &rendered(&["first", "", "second\n", "third"]),
        )
        .unwrap();

        assert_eq!(fs::read_to_string(output).unwrap(), "firstsecond\nthird");
    }

    #[test]
    fn writes_split_results_to_their_paired_paths_exactly() {
        let temp = tempdir().unwrap();
        let data_files = vec![
            PathBuf::from("inputs/first.json"),
            PathBuf::from("inputs/second.json"),
        ];
        let output = temp.path().join("{name}.conf").to_str().unwrap().to_owned();
        let plan = plan_output(Some(&output), &data_files).unwrap();

        write_output(&plan, &rendered(&["first result", "second result\n"])).unwrap();

        assert_eq!(
            fs::read_to_string(temp.path().join("first.conf")).unwrap(),
            "first result"
        );
        assert_eq!(
            fs::read_to_string(temp.path().join("second.conf")).unwrap(),
            "second result\n"
        );
    }

    #[test]
    fn rejects_split_result_count_mismatches_before_writing() {
        let temp = tempdir().unwrap();
        let plan = OutputPlan::Split(vec![
            temp.path().join("first.conf"),
            temp.path().join("second.conf"),
        ]);

        let error = write_output(&plan, &rendered(&["only one"])).unwrap_err();

        assert!(error.to_string().contains("2 output paths"));
        assert!(error.to_string().contains("1 rendered results"));
        assert!(!temp.path().join("first.conf").exists());
        assert!(!temp.path().join("second.conf").exists());
    }

    #[test]
    fn does_not_create_missing_output_directories() {
        let temp = tempdir().unwrap();
        let missing_directory = temp.path().join("missing");
        let output = missing_directory.join("combined.conf");

        let error = write_output(
            &OutputPlan::Combined(output),
            &rendered(&["rendered contents"]),
        )
        .unwrap_err();

        assert!(error.to_string().contains("combined.conf"));
        assert!(!missing_directory.exists());
    }
}
