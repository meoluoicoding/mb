use crate::app::AppContext;
use crate::cli::DiagnoseArgs;
use crate::output::{self, Envelope};
use anyhow::Result;
use serde::Serialize;
use std::path::PathBuf;

#[derive(Serialize)]
struct DiagRecord {
    level: String,
    code: Option<String>,
    message: String,
    path: String,
    line: usize,
    column: usize,
    line_end: Option<usize>,
    column_end: Option<usize>,
    related: Vec<RelatedSpan>,
    suggested_read: String,
}

#[derive(Serialize)]
struct RelatedSpan {
    path: String,
    line: usize,
    label: Option<String>,
}

#[derive(Serialize)]
struct DiagnoseData {
    summary: DiagnoseSummary,
    diagnostics: Vec<DiagRecord>,
    suggested_reads: Vec<String>,
}

#[derive(Serialize)]
struct DiagnoseSummary {
    errors: usize,
    warnings: usize,
}

fn parse_cargo_jsonl(content: &str) -> (Vec<DiagRecord>, Vec<String>) {
    let mut diagnostics = Vec::new();
    let mut suggested_reads = Vec::new();
    let mut _errors = 0usize;
    let mut _warnings = 0usize;

    for line in content.lines() {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(line) {
            if val.get("reason").and_then(|r| r.as_str()) == Some("compiler-message") {
                if let Some(msg) = val.get("message") {
                    let level = msg.get("level").and_then(|l| l.as_str()).unwrap_or("").to_string();
                    let message_text = msg.get("message").and_then(|m| m.as_str()).unwrap_or("").to_string();
                    let code = msg.get("code").and_then(|c| c.get("code")).and_then(|c| c.as_str()).map(|c| c.to_string());

                    match level.as_str() {
                        "error" => _errors += 1,
                        "warning" => _warnings += 1,
                        _ => {}
                    }

                    let mut path = String::new();
                    let mut line_start = 0usize;
                    let mut col_start = 0usize;
                    let mut line_end = 0usize;
                    let mut col_end = 0usize;
                    let mut related = Vec::new();

                    if let Some(spans) = msg.get("spans").and_then(|s| s.as_array()) {
                        for span in spans {
                            let is_primary = span.get("is_primary").and_then(|p| p.as_bool()).unwrap_or(false);
                            let span_path = span.get("file_name").and_then(|f| f.as_str()).unwrap_or("").to_string();
                            let span_line = span.get("line_start").and_then(|l| l.as_u64()).unwrap_or(0) as usize;
                            let span_col = span.get("column_start").and_then(|c| c.as_u64()).unwrap_or(0) as usize;

                            if is_primary && !span_path.is_empty() && span_line > 0 {
                                path = span_path;
                                line_start = span_line;
                                col_start = span_col;
                                line_end = span.get("line_end").and_then(|l| l.as_u64()).unwrap_or(0) as usize;
                                col_end = span.get("column_end").and_then(|c| c.as_u64()).unwrap_or(0) as usize;
                            } else if !span_path.is_empty() {
                                let label = span.get("label").and_then(|l| l.as_str()).map(|l| l.to_string());
                                related.push(RelatedSpan {
                                    path: span_path,
                                    line: span_line,
                                    label,
                                });
                            }
                        }
                    }

                    if !path.is_empty() && line_start > 0 {
                        let suggested = format!("mb around {path} --line {line_start} --context 40");
                        suggested_reads.push(suggested.clone());

                        diagnostics.push(DiagRecord {
                            level,
                            code,
                            message: message_text,
                            path,
                            line: line_start,
                            column: col_start,
                            line_end: Some(line_end),
                            column_end: Some(col_end),
                            related,
                            suggested_read: suggested,
                        });
                    }
                }
            }
        }
    }

    // Sort: errors first, then warnings, then by path/line
    diagnostics.sort_by(|a, b| {
        let a_priority = if a.level == "error" { 0 } else { 1 };
        let b_priority = if b.level == "error" { 0 } else { 1 };
        a_priority
            .cmp(&b_priority)
            .then(a.path.cmp(&b.path))
            .then(a.line.cmp(&b.line))
    });

    // Deduplicate
    diagnostics.dedup_by(|a, b| a.path == b.path && a.line == b.line && a.message == b.message);

    suggested_reads.sort();
    suggested_reads.dedup();

    (diagnostics, suggested_reads)
}

pub fn run(args: DiagnoseArgs, ctx: &AppContext, json: bool) -> Result<()> {
    let log_path = if let Some(p) = args.path {
        PathBuf::from(p)
    } else {
        let default_path = ctx.root.join(".mb/logs/latest-check.jsonl");
        if default_path.exists() {
            default_path
        } else {
            return Err(anyhow::anyhow!("no log file found; run `mb check --fast` first"));
        }
    };

    let content = std::fs::read_to_string(&log_path)?;
    let (diagnostics, _) = parse_cargo_jsonl(&content);

    let errors = diagnostics.iter().filter(|d| d.level == "error").count();
    let warnings = diagnostics.iter().filter(|d| d.level == "warning").count();

    let suggested_reads: Vec<String> = diagnostics.iter().map(|d| d.suggested_read.clone()).collect();

    let data = DiagnoseData {
        summary: DiagnoseSummary { errors, warnings },
        diagnostics,
        suggested_reads,
    };

    let has_errors = errors > 0;

    if json {
        let mut envelope = Envelope::success("diagnose", data);
        if has_errors {
            envelope.ok = false;
        }
        output::print_json(&envelope);
    } else {
        println!("Diagnostics from: {}", log_path.to_string_lossy());
        println!();
        println!("Errors: {errors}");
        println!("Warnings: {warnings}");
        println!();

        for (i, diag) in data.diagnostics.iter().enumerate() {
            let code_str = diag.code.as_deref().unwrap_or("");
            println!("{}) {}:{}:{}", i + 1, diag.path, diag.line, diag.column);
            if !code_str.is_empty() {
                println!("   {code_str}: {}", diag.message);
            } else {
                println!("   {}", diag.message);
            }

            for rel in &diag.related {
                let label_str = rel.label.as_deref().unwrap_or("");
                println!("   --> {}:{}: {label_str}", rel.path, rel.line);
            }
            println!();
        }

        if !data.suggested_reads.is_empty() {
            println!("Suggested reads:");
            for s in &data.suggested_reads {
                println!("  {s}");
            }
        }
    }

    if has_errors {
        std::process::exit(4);
    }

    Ok(())
}
