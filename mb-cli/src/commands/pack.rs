use crate::app::AppContext;
use crate::cli::PackArgs;
use crate::output::{self, Envelope};
use anyhow::Result;
use serde::Serialize;

#[derive(Serialize)]
struct PackData {
    project_type: String,
    main_language: String,
    important_files: Vec<String>,
    relevant_snippets: Vec<String>,
    diagnostics_summary: Option<serde_json::Value>,
    changed_files: Vec<String>,
    suggested_reads: Vec<String>,
    suggested_checks: Vec<String>,
}

pub fn run(args: PackArgs, ctx: &AppContext, json: bool) -> Result<()> {
    let mut data = PackData {
        project_type: ctx.config.project_type.clone(),
        main_language: ctx.config.main_language.clone(),
        important_files: ctx.config.important_files.clone(),
        relevant_snippets: Vec::new(),
        diagnostics_summary: None,
        changed_files: Vec::new(),
        suggested_reads: Vec::new(),
        suggested_checks: Vec::new(),
    };

    // Read diagnostics if available
    let summary_path = ctx.root.join(".mb/logs/latest-check.summary.json");
    if summary_path.exists() {
        if let Ok(content) = std::fs::read_to_string(&summary_path) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&content) {
                data.diagnostics_summary = Some(val);
            }
        }
    }

    // Get changed files if requested
    if args.changed {
        let output = std::process::Command::new("git")
            .args(["diff", "--name-only"])
            .current_dir(&ctx.root)
            .output();
        if let Ok(out) = output {
            let stdout = String::from_utf8_lossy(&out.stdout);
            data.changed_files = stdout.lines().map(|l| l.to_string()).collect();
        }
    }

    // Search for symbol if requested
    if let Some(sym) = &args.symbol {
        data.suggested_reads
            .push(format!("mb locate {sym}"));
        data.suggested_reads
            .push(format!("mb grep \"{sym}\" --context 3"));
    }

    // Search for query tokens
    if let Some(query) = &args.query {
        for token in query.split_whitespace() {
            data.suggested_reads
                .push(format!("mb grep \"{token}\" --context 3"));
        }
    }

    data.suggested_checks.push("mb check --fast".to_string());
    data.suggested_checks
        .push("mb diagnose --json".to_string());

    if json {
        let envelope = Envelope::success("pack", data);
        output::print_json(&envelope);
    } else {
        println!("Project type: {}", data.project_type);
        println!("Main language: {}", data.main_language);
        println!();

        if !data.important_files.is_empty() {
            println!("Important files:");
            for f in &data.important_files {
                println!("  {f}");
            }
            println!();
        }

        if !data.changed_files.is_empty() {
            println!("Changed files:");
            for f in &data.changed_files {
                println!("  {f}");
            }
            println!();
        }

        if let Some(ref summary) = data.diagnostics_summary {
            println!("Latest diagnostics: {summary}");
            println!();
        }

        println!("Suggested reads:");
        for s in &data.suggested_reads {
            println!("  {s}");
        }
        println!();

        println!("Suggested checks:");
        for s in &data.suggested_checks {
            println!("  {s}");
        }
    }

    Ok(())
}
