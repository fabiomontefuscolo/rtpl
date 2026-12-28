// Copyright (c) 2025 rtpl Contributors
// SPDX-License-Identifier: MIT
//
mod cli;
mod data;
mod filters;
mod output;
mod template;

use anyhow::{Context, Result};
use cli::parse_args;
use data::{add_environment_to_context, load_data_inputs};
use output::{plan_output, write_output};
use template::{load_template, TemplateRenderer};

fn main() -> Result<()> {
    let args = parse_args();
    let output_plan = plan_output(args.output.as_deref(), &args.data_files)
        .context("Failed to validate output")?;
    let template_content = load_template(&args.template).context("Failed to load template")?;
    let renderer =
        TemplateRenderer::new(&template_content).context("Failed to compile template")?;
    let mut inputs = load_data_inputs(&args.data_files).context("Failed to load data")?;
    let mut results = Vec::with_capacity(inputs.len());

    for (index, context) in inputs.iter_mut().enumerate() {
        add_environment_to_context(context);
        let source = args
            .data_files
            .get(index)
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "stdin".to_string());
        results.push(
            renderer
                .render(context)
                .with_context(|| format!("Failed to render data input: {source}"))?,
        );
    }

    write_output(&output_plan, &results).context("Failed to write output")?;
    Ok(())
}
