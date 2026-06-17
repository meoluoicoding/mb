use crate::app::AppContext;
use crate::cli::IssueArgs;
use crate::index::sqlite::{FindingRecord, Index};
use crate::output::{self, Envelope};
use anyhow::Result;
use serde::Serialize;

#[derive(Serialize)]
struct IssueData {
    query: String,
    project_type: String,
    main_language: String,
    latest_diagnostics: Option<serde_json::Value>,
    memory_hits: Vec<FindingRecord>,
    related_chunks: Vec<crate::index::search::SearchResult>,
    suggested_reads: Vec<String>,
    suggested_commands: Vec<String>,
}

pub fn run(args: IssueArgs, ctx: &AppContext, json: bool) -> Result<()> {
    let db_path = ctx.root.join(".mb/index.sqlite");
    let index = Index::new(db_path.clone());

    let project_type = if ctx.config.project_type.is_empty() {
        match crate::project::detect::detect_project(&ctx.root) {
            crate::project::detect::ProjectType::Rust => "Rust project".to_string(),
            crate::project::detect::ProjectType::Cpp => "C++ project".to_string(),
            crate::project::detect::ProjectType::Node => "Node project".to_string(),
            crate::project::detect::ProjectType::Unknown => "unknown".to_string(),
        }
    } else {
        ctx.config.project_type.clone()
    };
    let main_language = if ctx.config.main_language.is_empty() {
        crate::project::detect::detect_language(&ctx.root).to_string()
    } else {
        ctx.config.main_language.clone()
    };

    let latest_diagnostics = std::fs::read_to_string(ctx.root.join(".mb/logs/latest-check.summary.json"))
        .ok()
        .and_then(|content| serde_json::from_str::<serde_json::Value>(&content).ok());

    let mut memory_hits = index.recall_findings(&args.query, args.limit.min(6)).unwrap_or_default();
    if memory_hits.is_empty() {
        memory_hits = index.recent_findings(args.limit.min(3)).unwrap_or_default();
    }
    let related_chunks = if db_path.exists() {
        index.search(&args.query, args.limit)?
    } else {
        Vec::new()
    };

    let mut suggested_reads: Vec<String> = related_chunks
        .iter()
        .take(4)
        .map(|result| format!("mb around {} --line {} --context 20", result.path, result.line_start))
        .collect();
    if suggested_reads.is_empty() {
        suggested_reads.push(format!("mb grep \"{}\" --context 3", args.query));
    }

    let mut suggested_commands = vec![
        format!("mb recall \"{}\"", args.query),
        format!("mb search \"{}\"", args.query),
        "mb diagnose".to_string(),
        "mb diff --name-only".to_string(),
    ];
    if !db_path.exists() {
        suggested_commands.insert(1, "mb index build".to_string());
    }

    let data = IssueData {
        query: args.query,
        project_type,
        main_language,
        latest_diagnostics,
        memory_hits,
        related_chunks,
        suggested_reads,
        suggested_commands,
    };

    if json {
        let mut envelope = Envelope::success("issue", data)
            .with_source(vec!["memory".to_string(), "index".to_string(), "diagnostics-cache".to_string()]);
        envelope = envelope.with_freshness(if db_path.exists() { "fresh-index" } else { "live-fs" });
        output::print_json(&envelope);
    } else {
        println!("Issue: {}", data.query);
        println!("Project: {} ({})", data.project_type, data.main_language);
        println!();

        if let Some(diag) = &data.latest_diagnostics {
            println!("Latest diagnostics: {diag}");
            println!();
        }

        if !data.memory_hits.is_empty() {
            println!("Memory hits:");
            for finding in data.memory_hits.iter().take(4) {
                println!("#{} [{}] {}", finding.id, finding.category, finding.content);
                if let Some(path) = &finding.path {
                    println!("  path: {path}");
                }
            }
            println!();
        }

        if !data.related_chunks.is_empty() {
            println!("Related chunks:");
            for result in data.related_chunks.iter().take(4) {
                println!("  {}:{}-{} score={:.1}", result.path, result.line_start, result.line_end, result.score);
                let snippet = result.snippet.replace("<b>", "").replace("</b>", "");
                if !snippet.is_empty() {
                    println!("    {}", snippet.chars().take(120).collect::<String>());
                }
            }
            println!();
        }

        println!("Suggested reads:");
        for read in &data.suggested_reads {
            println!("  {read}");
        }
        println!();

        println!("Suggested commands:");
        for command in &data.suggested_commands {
            println!("  {command}");
        }
    }

    Ok(())
}
