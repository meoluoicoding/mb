use crate::app::AppContext;
use crate::cli::DiffArgs;
use crate::fs::classify::{classify, FileKind};
use crate::output::{self, Envelope};
use anyhow::Result;
use serde::Serialize;
use std::path::Path;
use std::process::Command;

#[derive(Serialize)]
struct DiffData {
    staged: bool,
    path: Option<String>,
    name_only: bool,
    files: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    diff: Option<String>,
}

pub fn run(args: DiffArgs, ctx: &AppContext, json: bool) -> Result<()> {
    let mut git_args: Vec<String> = vec!["diff".to_string()];
    if args.staged {
        git_args.push("--cached".to_string());
    }

    if args.name_only {
        git_args.push("--name-only".to_string());
    } else {
        git_args.push("--unified=3".to_string());
    }

    let normalized_path = args.path.as_ref().map(|path| ctx.strip_root(&ctx.normalize_path(path)));
    if let Some(ref path) = normalized_path {
        git_args.push("--".to_string());
        git_args.push(path.clone());
    }

    let output = Command::new("git")
        .args(&git_args)
        .current_dir(&ctx.root)
        .output()?;

    if !output.status.success() {
        return Err(anyhow::anyhow!(
            "git diff failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }

    let stdout = String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n");
    let mut warnings = Vec::new();
    let mut truncated = false;

    let data = if args.name_only {
        let files = stdout
            .lines()
            .filter_map(|line| normalize_diff_path(line, ctx))
            .filter(|path| !is_low_signal_diff_path(path))
            .collect();
        DiffData {
            staged: args.staged,
            path: normalized_path.clone(),
            name_only: true,
            files,
            diff: None,
        }
    } else {
        let (diff_text, was_truncated) = truncate_diff(&stdout, args.max_lines);
        if was_truncated {
            truncated = true;
            warnings.push(format!(
                "diff truncated to {} lines; use --max-lines to raise cap",
                args.max_lines
            ));
        }
        let files = extract_changed_files(&stdout, ctx);
        DiffData {
            staged: args.staged,
            path: normalized_path.clone(),
            name_only: false,
            files,
            diff: Some(diff_text),
        }
    };

    if json {
        let mut envelope = Envelope::success("diff", data).with_source(vec!["git".to_string()]);
        if !warnings.is_empty() {
            envelope = envelope.with_warnings(warnings);
        }
        if truncated {
            envelope = envelope.truncated();
        }
        output::print_json(&envelope);
    } else if args.name_only {
        if data.files.is_empty() {
            println!("No changed files.");
        } else {
            for file in &data.files {
                println!("{file}");
            }
        }
    } else {
        if let Some(diff) = &data.diff {
            if diff.trim().is_empty() {
                println!("No diff.");
            } else {
                print!("{diff}");
                if !diff.ends_with('\n') {
                    println!();
                }
            }
        }
        for warning in warnings {
            eprintln!("warning: {warning}");
        }
    }

    Ok(())
}

fn extract_changed_files(diff_text: &str, ctx: &AppContext) -> Vec<String> {
    let mut files = Vec::new();
    for line in diff_text.lines() {
        if let Some(path) = line.strip_prefix("+++ b/") {
            if path != "/dev/null" {
                if let Some(path) = normalize_diff_path(path, ctx) {
                    if !is_low_signal_diff_path(&path) {
                        files.push(path);
                    }
                }
            }
        }
    }
    files.sort();
    files.dedup();
    files
}

fn truncate_diff(diff_text: &str, max_lines: usize) -> (String, bool) {
    if max_lines == 0 {
        return (String::new(), !diff_text.is_empty());
    }

    let lines: Vec<&str> = diff_text.lines().collect();
    if lines.len() <= max_lines {
        return (diff_text.to_string(), false);
    }

    let truncated = lines[..max_lines].join("\n");
    (format!("{truncated}\n"), true)
}

fn normalize_diff_path(path: &str, ctx: &AppContext) -> Option<String> {
    let trimmed = path.trim().replace('\\', "/");
    if trimmed.is_empty() {
        return None;
    }

    let root_name = ctx
        .root
        .file_name()
        .map(|name| name.to_string_lossy().replace('\\', "/"));

    if let Some(root_name) = root_name {
        let prefix = format!("{root_name}/");
        if trimmed.starts_with(&prefix) {
            return Some(trimmed[prefix.len()..].to_string());
        }
    }

    Some(trimmed)
}

fn is_low_signal_diff_path(path: &str) -> bool {
    if path.starts_with("target/") || path.starts_with(".mb/") {
        return true;
    }

    let normalized = path.replace('\\', "/");
    if normalized.contains("/.fingerprint/")
        || normalized.contains("/incremental/")
        || normalized.contains("/flycheck")
        || normalized.contains("/deps/")
    {
        return true;
    }

    let p = Path::new(&normalized);
    let file_name = p.file_name().and_then(|name| name.to_str()).unwrap_or("");
    if matches!(file_name, ".rustc_info.json" | ".cargo-artifact-lock" | "CACHEDIR.TAG") {
        return true;
    }

    let ext = p.extension().and_then(|ext| ext.to_str()).unwrap_or("");
    if matches!(ext, "exe" | "pdb" | "rlib" | "rmeta" | "dll") {
        return true;
    }
    if ext == "d" && normalized.contains("/target/") {
        return true;
    }

    let kind = classify(p);
    matches!(kind, FileKind::Logs) && normalized.contains("/target/")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn test_ctx() -> AppContext {
        AppContext {
            root: PathBuf::from(r"C:\repo\mb-cli"),
            config: crate::config::Config::default(),
        }
    }

    #[test]
    fn truncate_diff_limits_output() {
        let input = "a\nb\nc\nd\n";
        let (output, truncated) = truncate_diff(input, 2);
        assert_eq!(output, "a\nb\n");
        assert!(truncated);
    }

    #[test]
    fn extract_changed_files_parses_unified_diff() {
        let ctx = test_ctx();
        let diff = "\
diff --git a/src/main.rs b/src/main.rs
+++ b/src/main.rs
@@
diff --git a/README.md b/README.md
+++ b/README.md
@@";
        let files = extract_changed_files(diff, &ctx);
        assert_eq!(files, vec!["README.md".to_string(), "src/main.rs".to_string()]);
    }

    #[test]
    fn normalize_and_filter_name_only_paths() {
        let ctx = test_ctx();
        assert_eq!(
            normalize_diff_path("mb-cli/src/main.rs", &ctx),
            Some("src/main.rs".to_string())
        );
        assert!(is_low_signal_diff_path("target/debug/mb.exe"));
        assert!(!is_low_signal_diff_path("src/main.rs"));
    }
}
