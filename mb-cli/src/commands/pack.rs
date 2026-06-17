use crate::app::AppContext;
use crate::cli::PackArgs;
use crate::fs::classify::{classify, FileKind};
use crate::output::{self, Envelope};
use anyhow::Result;
use serde::Serialize;
use std::path::Path;

#[derive(Serialize)]
struct PackData {
    project_type: String,
    main_language: String,
    important_files: Vec<String>,
    relevant_snippets: Vec<SnippetItem>,
    diagnostics_summary: Option<serde_json::Value>,
    changed_files: Vec<String>,
    suggested_reads: Vec<String>,
    suggested_checks: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cost_hint: Option<CostHint>,
    #[serde(skip_serializing_if = "Option::is_none")]
    freshness: Option<String>,
}

#[derive(Serialize)]
struct SnippetItem {
    path: String,
    line_start: usize,
    line_end: usize,
    symbol_name: Option<String>,
    snippet: String,
}

#[derive(Serialize, Clone)]
struct CostHint {
    estimated_tokens: usize,
    strategy: String,
}

const MAX_PACK_SNIPPETS: usize = 8;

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
        cost_hint: None,
        freshness: None,
    };

    // Detect project type / language if not in config
    if data.project_type.is_empty() {
        let ptype = format!("{:?}", crate::project::detect::detect_project(&ctx.root));
        let lang = crate::project::detect::detect_language(&ctx.root).to_string();
        data.project_type = ptype;
        data.main_language = lang;
    }

    // Read diagnostics if available
    let summary_path = ctx.root.join(".mb/logs/latest-check.summary.json");
    if summary_path.exists() {
        if let Ok(content) = std::fs::read_to_string(&summary_path) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&content) {
                data.diagnostics_summary = Some(val);
            }
        }
    }

    // Get changed files
    if args.changed {
        let output = std::process::Command::new("git")
            .args(["diff", "--name-only"])
            .current_dir(&ctx.root)
            .output();
        if let Ok(out) = output {
            let stdout = String::from_utf8_lossy(&out.stdout);
            data.changed_files = stdout
                .lines()
                .filter_map(|line| normalize_changed_path(line, ctx))
                .filter(|path| !is_low_signal_changed_path(path))
                .collect();
        }
    }

    // Try index-based search if index exists
    let db_path = ctx.root.join(".mb/index.sqlite");
    let mut used_index = false;
    let mut total_estimated_tokens: usize = 0;

    if db_path.exists() {
        used_index = true;
        let index = crate::index::sqlite::Index::new(db_path.clone());

        // Search by query if provided
        if let Some(ref query) = args.query {
            if let Ok(results) = index.search(query, 8) {
                for r in &results {
                    push_snippet(&mut data.relevant_snippets, r, &mut total_estimated_tokens);
                }
            }
        }

        // Search by symbol if provided
        if let Some(ref sym) = args.symbol {
            if let Ok(results) = index.search(sym, 4) {
                for r in &results {
                    push_snippet(&mut data.relevant_snippets, r, &mut total_estimated_tokens);
                }
            }
        }

        // If changed files requested, search for them too
        if args.changed && args.query.is_none() && args.symbol.is_none() {
            for changed in data.changed_files.iter().take(4) {
                if let Ok(results) = index.search(changed, 2) {
                    for r in &results {
                        push_snippet(&mut data.relevant_snippets, r, &mut total_estimated_tokens);
                    }
                }
            }
        }

        data.freshness = Some("fresh-index".to_string());
    } else {
        data.freshness = Some("live-fs".to_string());

        // Fallback: do grep-based search
        if let Some(ref query) = args.query {
            for token in query.split_whitespace() {
                data.suggested_reads
                    .push(format!("mb grep \"{token}\" --context 3"));
            }
        }
    }

    // Search for symbol suggestions
    if let Some(ref sym) = args.symbol {
        data.suggested_reads
            .push(format!("mb locate {sym}"));
        data.suggested_reads
            .push(format!("mb grep \"{sym}\" --context 3"));
    }

    // Search for query tokens as suggested reads
    if let Some(ref query) = args.query {
        for token in query.split_whitespace() {
            let found = data.suggested_reads.iter().any(|r| r.contains(token));
            if !found {
                data.suggested_reads
                    .push(format!("mb grep \"{token}\" --context 3"));
            }
        }
    }

    data.suggested_checks.push("mb check --fast".to_string());
    data.suggested_checks
        .push("mb diagnose --json".to_string());

    if !db_path.exists() {
        data.suggested_checks
            .push("mb index build".to_string());
    }

    // Compute cost hint
    if used_index {
        data.cost_hint = Some(CostHint {
            estimated_tokens: total_estimated_tokens + 120, // overhead
            strategy: "indexed-chunk".to_string(),
        });
    }
    let cost_hint = data.cost_hint.clone();
    let freshness = data.freshness.clone();

    if json {
        let mut envelope = Envelope::success("pack", data).with_source(vec![
            if used_index {
                "index".to_string()
            } else {
                "live-fs".to_string()
            },
            "diagnostics-cache".to_string(),
        ]);
        if let Some(cost) = cost_hint.or_else(|| {
            if used_index {
                Some(CostHint {
                    estimated_tokens: total_estimated_tokens + 120,
                    strategy: "indexed-chunk".to_string(),
                })
            } else {
                None
            }
        }) {
            envelope = envelope.with_cost(cost.estimated_tokens, &cost.strategy);
        }
        if let Some(freshness) = freshness {
            envelope = envelope.with_freshness(&freshness);
        }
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

        if !data.relevant_snippets.is_empty() {
            println!("Relevant snippets:");
            for s in &data.relevant_snippets {
                if let Some(ref sym) = s.symbol_name {
                    println!("  {}:{} -> {} ({})", s.path, s.line_start, sym, s.snippet.chars().take(80).collect::<String>());
                } else {
                    println!("  {}:{}-{} => {}", s.path, s.line_start, s.line_end, s.snippet.chars().take(80).collect::<String>());
                }
            }
            println!();
        }

        if let Some(ref summary) = data.diagnostics_summary {
            println!("Latest diagnostics: {summary}");
            println!();
        }

        if !data.suggested_reads.is_empty() {
            println!("Suggested reads:");
            for s in &data.suggested_reads {
                println!("  {s}");
            }
            println!();
        }

        println!("Suggested checks:");
        for s in &data.suggested_checks {
            println!("  {s}");
        }
    }

    Ok(())
}

fn normalize_changed_path(line: &str, ctx: &AppContext) -> Option<String> {
    let trimmed = line.trim().replace('\\', "/");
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

fn is_low_signal_changed_path(path: &str) -> bool {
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

fn push_snippet(
    snippets: &mut Vec<SnippetItem>,
    result: &crate::index::search::SearchResult,
    total_estimated_tokens: &mut usize,
) {
    if snippets.len() >= MAX_PACK_SNIPPETS {
        return;
    }

    let exists = snippets.iter().any(|snippet| {
        snippet.path == result.path && snippet.line_start == result.line_start
    });
    if exists {
        return;
    }

    *total_estimated_tokens += result.token_estimate;
    snippets.push(SnippetItem {
        path: result.path.clone(),
        line_start: result.line_start,
        line_end: result.line_end,
        symbol_name: result.symbol_name.clone(),
        snippet: result.snippet.replace("<b>", "").replace("</b>", ""),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_signal_changed_paths_are_filtered() {
        assert!(is_low_signal_changed_path("target/debug/mb.exe"));
        assert!(is_low_signal_changed_path(".mb/logs/latest-check.jsonl"));
        assert!(is_low_signal_changed_path("target/debug/deps/mb.d"));
        assert!(is_low_signal_changed_path("target/flycheck0/stdout"));
        assert!(!is_low_signal_changed_path("src/commands/pack.rs"));
        assert!(!is_low_signal_changed_path("README.md"));
    }
}
