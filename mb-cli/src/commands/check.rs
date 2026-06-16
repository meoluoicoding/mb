use crate::app::AppContext;
use crate::cli::CheckArgs;
use crate::output::{self, Envelope};
use anyhow::Result;
use serde::Serialize;
use std::process::Command;

#[derive(Serialize)]
struct CheckData {
    command: String,
    success: bool,
    errors: usize,
    warnings: usize,
    diagnostics: Vec<serde_json::Value>,
    suggested_reads: Vec<String>,
}

pub fn run(args: CheckArgs, ctx: &AppContext, json: bool) -> Result<()> {
    let cmd = if args.fast {
        ctx.config
            .commands
            .check_fast
            .clone()
            .unwrap_or_else(|| "cargo check --message-format=json".to_string())
    } else if args.full {
        ctx.config
            .commands
            .check_full
            .clone()
            .unwrap_or_else(|| "cargo fmt --check && cargo clippy --message-format=json && cargo test --message-format=json && cargo build --release --message-format=json".to_string())
    } else {
        ctx.config
            .commands
            .check_fast
            .clone()
            .unwrap_or_else(|| "cargo check --message-format=json".to_string())
    };

    // Run the command. If it contains shell operators, run via the system shell.
    let output = if cmd.contains("&&") || cmd.contains("|") || cmd.contains(";") || cmd.contains(">") {
        #[cfg(target_os = "windows")]
        let mut command = Command::new("cmd");
        #[cfg(target_os = "windows")]
        command.args(["/C", &cmd]);
        #[cfg(not(target_os = "windows"))]
        let mut command = Command::new("sh");
        #[cfg(not(target_os = "windows"))]
        command.args(["-c", &cmd]);
        command.current_dir(&ctx.root).output()?
    } else {
        let parts: Vec<&str> = cmd.split_whitespace().collect();
        Command::new(parts[0])
            .args(&parts[1..])
            .current_dir(&ctx.root)
            .output()?
    };

    // Save logs
    let log_dir = ctx.root.join(".mb/logs");
    let _ = std::fs::create_dir_all(&log_dir);

    let jsonl_path = log_dir.join("latest-check.jsonl");
    std::fs::write(&jsonl_path, &output.stdout)?;

    let txt_path = log_dir.join("latest-check.txt");
    std::fs::write(&txt_path, &output.stderr)?;

    // Parse diagnostics
    let stdout_str = String::from_utf8_lossy(&output.stdout);
    let mut errors = 0usize;
    let mut warnings = 0usize;
    let mut diagnostics = Vec::new();
    let mut suggested_reads = Vec::new();

    for line in stdout_str.lines() {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(line) {
            if val.get("reason").and_then(|r| r.as_str()) == Some("compiler-message") {
                if let Some(msg) = val.get("message") {
                    let level = msg.get("level").and_then(|l| l.as_str()).unwrap_or("");
                    let message_text = msg.get("message").and_then(|m| m.as_str()).unwrap_or("");
                    let code = msg
                        .get("code")
                        .and_then(|c| c.get("code"))
                        .and_then(|c| c.as_str());

                    let mut path = String::new();
                    let mut line_start = 0usize;
                    let mut col_start = 0usize;

                    if let Some(spans) = msg.get("spans").and_then(|s| s.as_array()) {
                        for span in spans {
                            if span.get("is_primary").and_then(|p| p.as_bool()).unwrap_or(false) {
                                path = span
                                    .get("file_name")
                                    .and_then(|f| f.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                line_start = span
                                    .get("line_start")
                                    .and_then(|l| l.as_u64())
                                    .unwrap_or(0) as usize;
                                col_start = span
                                    .get("column_start")
                                    .and_then(|c| c.as_u64())
                                    .unwrap_or(0) as usize;
                            }
                        }
                    }

                    match level {
                        "error" | "error[E" => errors += 1,
                        "warning" => warnings += 1,
                        _ => {}
                    }

                    if !path.is_empty() && line_start > 0 {
                        let suggested = format!("mb around {path} --line {line_start} --context 40");
                        suggested_reads.push(suggested.clone());

                        let diag = serde_json::json!({
                            "level": level,
                            "code": code,
                            "message": message_text,
                            "path": path,
                            "line": line_start,
                            "column": col_start,
                            "suggested_read": suggested,
                        });
                        diagnostics.push(diag);
                    }
                }
            }
        }
    }

    let success = output.status.success();
    suggested_reads.sort();
    suggested_reads.dedup();

    if json {
        let data = CheckData {
            command: cmd,
            success,
            errors,
            warnings,
            diagnostics,
            suggested_reads,
        };
        let envelope = Envelope::success("check", data);
        output::print_json(&envelope);
    } else {
        if success {
            println!("{cmd}: success");
        } else {
            println!("{cmd}: failed");
        }
        println!();
        println!("Errors: {errors}");
        println!("Warnings: {warnings}");
        println!();

        for (i, diag) in diagnostics.iter().enumerate() {
            let level = diag.get("level").and_then(|l| l.as_str()).unwrap_or("");
            let code = diag.get("code").and_then(|c| c.as_str()).unwrap_or("");
            let path = diag.get("path").and_then(|p| p.as_str()).unwrap_or("");
            let line = diag.get("line").and_then(|l| l.as_u64()).unwrap_or(0);
            let message = diag.get("message").and_then(|m| m.as_str()).unwrap_or("");

            println!("{}) {}:{}: {}", i + 1, path, line, level);
            if !code.is_empty() {
                println!("   {code}: {message}");
            } else {
                println!("   {message}");
            }
            println!();
        }

        if !suggested_reads.is_empty() {
            println!("Suggested read:");
            for s in &suggested_reads {
                println!("  {s}");
            }
        }
    }

    // Write summary
    let summary = serde_json::json!({
        "success": success,
        "errors": errors,
        "warnings": warnings,
    });
    let _ = std::fs::write(log_dir.join("latest-check.summary.json"), serde_json::to_string_pretty(&summary).unwrap_or_default());

    if !success {
        std::process::exit(4);
    }

    Ok(())
}
