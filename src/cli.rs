// Copyright (c) 2025 rtpl Contributors
// SPDX-License-Identifier: MIT
//
use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// Template file to render.
    #[arg(short, long, value_name = "FILE")]
    pub template: PathBuf,

    /// Combined output file or per-input pattern containing `{name}`.
    #[arg(short, long, value_name = "FILE")]
    pub output: Option<String>,

    /// JSON object data files rendered independently in the supplied order.
    #[arg(value_name = "DATA_FILE")]
    pub data_files: Vec<PathBuf>,
}

pub fn parse_args() -> Args {
    Args::parse()
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::error::ErrorKind;

    #[test]
    fn requires_a_template() {
        for arguments in [vec!["rtpl"], vec!["rtpl", "data.json"]] {
            let error = Args::try_parse_from(arguments).unwrap_err();

            assert_eq!(error.kind(), ErrorKind::MissingRequiredArgument);
        }
    }

    #[test]
    fn parses_short_template_without_data_files() {
        let args = Args::try_parse_from(["rtpl", "-t", "config.j2"]).unwrap();

        assert_eq!(args.template, PathBuf::from("config.j2"));
        assert_eq!(args.output, None);
        assert!(args.data_files.is_empty());
    }

    #[test]
    fn parses_long_template_and_output() {
        let args = Args::try_parse_from([
            "rtpl",
            "--template",
            "templates/config.j2",
            "--output",
            "rendered/{name}.conf",
        ])
        .unwrap();

        assert_eq!(args.template, PathBuf::from("templates/config.j2"));
        assert_eq!(args.output.as_deref(), Some("rendered/{name}.conf"));
    }

    #[test]
    fn parses_short_output() {
        let args = Args::try_parse_from([
            "rtpl",
            "-t",
            "config.j2",
            "-o",
            "combined.conf",
            "data.json",
        ])
        .unwrap();

        assert_eq!(args.output.as_deref(), Some("combined.conf"));
        assert_eq!(args.data_files, vec![PathBuf::from("data.json")]);
    }

    #[test]
    fn rejects_legacy_input_options() {
        for arguments in [
            vec!["rtpl", "-t", "config.j2", "--stdin", "data"],
            vec!["rtpl", "-t", "config.j2", "--data-file", "data.json"],
        ] {
            let error = Args::try_parse_from(arguments).unwrap_err();

            assert_eq!(error.kind(), ErrorKind::UnknownArgument);
        }
    }

    #[test]
    fn preserves_positional_data_file_order() {
        let args = Args::try_parse_from([
            "rtpl",
            "-t",
            "config.j2",
            "defaults.json",
            "production.json",
            "extra.json",
        ])
        .unwrap();

        assert_eq!(
            args.data_files,
            vec![
                PathBuf::from("defaults.json"),
                PathBuf::from("production.json"),
                PathBuf::from("extra.json"),
            ]
        );
    }
}
