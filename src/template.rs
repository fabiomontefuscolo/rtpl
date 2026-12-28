// Copyright (c) 2025 rtpl Contributors
// SPDX-License-Identifier: MIT
//
use anyhow::{Context, Result};
use serde_json::Value;
use std::fs;
use std::io::Read;
use std::path::Path;
use tera::{Context as TeraContext, Tera};

use crate::filters::register_filters;

const TEMPLATE_NAME: &str = "template";

pub struct TemplateRenderer {
    tera: Tera,
}

impl TemplateRenderer {
    pub fn new(template_content: &str) -> Result<Self> {
        let mut tera = Tera::default();
        register_filters(&mut tera);
        tera.add_raw_template(TEMPLATE_NAME, template_content)
            .context("Failed to add template to Tera")?;

        Ok(Self { tera })
    }

    pub fn render(&self, context: &Value) -> Result<String> {
        let context = match context {
            Value::Object(map) => {
                let mut tera_context = TeraContext::new();
                for (key, value) in map {
                    tera_context.insert(key, value);
                }
                tera_context
            }
            _ => TeraContext::new(),
        };

        self.tera
            .render(TEMPLATE_NAME, &context)
            .context("Failed to render template")
    }
}

pub fn load_template(template_file: &Path) -> Result<String> {
    let mut buffer = String::new();
    fs::File::open(template_file)
        .with_context(|| format!("Failed to open template file: {}", template_file.display()))?
        .read_to_string(&mut buffer)
        .context("Failed to read template from file")?;
    Ok(buffer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn loads_template_content_from_file() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let template_content = "Hello {{ name }}!";
        write!(temp_file, "{}", template_content).unwrap();

        let result = load_template(temp_file.path()).unwrap();

        assert_eq!(result, template_content);
    }

    #[test]
    fn reports_template_load_errors_with_the_path() {
        let temp_file = NamedTempFile::new().unwrap();
        let template_path = temp_file.path().to_path_buf();
        drop(temp_file);

        let error = load_template(&template_path).unwrap_err();

        assert!(format!("{error:#}").contains(&format!(
            "Failed to open template file: {}",
            template_path.display()
        )));
    }

    #[test]
    fn rejects_invalid_templates_during_construction() {
        let error = match TemplateRenderer::new("{{ name ") {
            Ok(_) => panic!("invalid template should fail during construction"),
            Err(error) => error,
        };

        assert!(error.to_string().contains("Failed to add template to Tera"));
    }

    #[test]
    fn renders_repeatedly_without_context_leakage() {
        let renderer = TemplateRenderer::new(
            "{{ name }}:{{ first_only | default(value='') }}:{{ second_only | default(value='') }}",
        )
        .unwrap();
        let first = json!({"name": "first", "first_only": "first-only"});
        let second = json!({"name": "second", "second_only": "second-only"});

        assert_eq!(renderer.render(&first).unwrap(), "first:first-only:");
        assert_eq!(renderer.render(&second).unwrap(), "second::second-only");
        assert_eq!(renderer.render(&first).unwrap(), "first:first-only:");
    }

    #[test]
    fn preserves_input_order_when_results_are_collected() {
        let renderer = TemplateRenderer::new("{{ name }};").unwrap();
        let inputs = [
            json!({"name": "first"}),
            json!({"name": "second"}),
            json!({"name": "third"}),
        ];

        let results = inputs
            .iter()
            .map(|input| renderer.render(input))
            .collect::<Result<Vec<_>>>()
            .unwrap();

        assert_eq!(results.join(""), "first;second;third;");
    }

    #[test]
    fn renders_environment_from_each_context() {
        let renderer = TemplateRenderer::new("{{ _ENV.USER }}:{{ _ENV.MODE }};").unwrap();
        let contexts = [
            json!({"_ENV": {"USER": "alice", "MODE": "development"}}),
            json!({"_ENV": {"USER": "bob", "MODE": "production"}}),
        ];

        let results = contexts
            .iter()
            .map(|context| renderer.render(context))
            .collect::<Result<Vec<_>>>()
            .unwrap();

        assert_eq!(results.join(""), "alice:development;bob:production;");
    }

    #[test]
    fn renders_env_filter_with_dynamic_variable_name() {
        let renderer = TemplateRenderer::new("{{ variable_name | env }}").unwrap();
        let context = json!({"variable_name": "RTPL_TEST_TEMPLATE_ENV_DYNAMIC"});
        std::env::set_var("RTPL_TEST_TEMPLATE_ENV_DYNAMIC", "dynamic-value");

        let result = renderer.render(&context);
        std::env::remove_var("RTPL_TEST_TEMPLATE_ENV_DYNAMIC");

        assert_eq!(result.unwrap(), "dynamic-value");
    }

    #[test]
    fn registers_the_tojson_filter_during_construction() {
        let renderer =
            TemplateRenderer::new("{{ data | tojson }}|{{ data | tojson(indent=2) }}").unwrap();
        let context = json!({"data": {"key": "value"}});

        let result = renderer.render(&context).unwrap();

        assert_eq!(result, "{\"key\":\"value\"}|{\n  \"key\": \"value\"\n}");
    }

    #[test]
    fn preserves_empty_context_behavior_for_non_object_values() {
        let renderer = TemplateRenderer::new("{{ name | default(value='empty') }}").unwrap();

        for context in [json!(["value"]), json!("value"), json!(null)] {
            assert_eq!(renderer.render(&context).unwrap(), "empty");
        }
    }
}
