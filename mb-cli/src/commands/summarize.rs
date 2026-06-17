use crate::app::AppContext;
use crate::cli::SummarizeArgs;
use crate::fs::classify::{classify, FileKind};
use crate::output::{self, Envelope};
use anyhow::Result;
use serde::Serialize;
use std::path::Path;

#[derive(Serialize)]
struct FileSummaryData {
    mode: &'static str,
    path: String,
    kind: String,
    lines: usize,
    bytes: u64,
    symbols: Vec<SymbolSummary>,
    summary: String,
}

#[derive(Serialize)]
struct ProjectSummaryData {
    mode: &'static str,
    project_type: String,
    main_language: String,
    file_count: usize,
    important_files: Vec<String>,
    latest_diagnostics: Option<serde_json::Value>,
    index: Option<ProjectIndexSummary>,
    summary: String,
}

#[derive(Serialize)]
struct SymbolSummary {
    kind: String,
    name: String,
    line: usize,
}

#[derive(Serialize)]
struct ProjectIndexSummary {
    built: bool,
    file_count: usize,
    chunk_count: usize,
    symbol_count: usize,
    stale_count: usize,
}

pub fn run(args: SummarizeArgs, ctx: &AppContext, json: bool) -> Result<()> {
    if let Some(path_str) = args.path {
        return summarize_file(&path_str, ctx, json);
    }

    summarize_project(ctx, json)
}

fn summarize_file(path_str: &str, ctx: &AppContext, json: bool) -> Result<()> {
    let path = ctx.normalize_path(path_str);
    let display_path = ctx.strip_root(&path);
    let kind = kind_label(classify(&path)).to_string();
    let (lines, bytes) = crate::fs::read::count_lines(&path)?;
    let content = std::fs::read_to_string(&path)?;
    let mut symbols: Vec<SymbolSummary> = crate::commands::symbols::extract_raw_symbols(&display_path, &content)
        .into_iter()
        .map(|s| SymbolSummary {
            kind: s.kind,
            name: s.name,
            line: s.line,
        })
        .collect();
    symbols.sort_by(|a, b| a.line.cmp(&b.line).then(a.name.cmp(&b.name)));
    symbols.dedup_by(|a, b| a.line == b.line && a.name == b.name && a.kind == b.kind);
    let preview: Vec<String> = symbols
        .iter()
        .take(5)
        .map(|s| format!("{} {}@{}", s.kind, s.name, s.line))
        .collect();
    let summary = if preview.is_empty() {
        format!("{display_path} is a {kind} file with {lines} lines and {bytes} bytes.")
    } else {
        format!(
            "{display_path} is a {kind} file with {lines} lines and {bytes} bytes. Key symbols: {}.",
            preview.join(", ")
        )
    };

    let data = FileSummaryData {
        mode: "file",
        path: display_path,
        kind,
        lines,
        bytes,
        symbols,
        summary,
    };

    if json {
        output::print_json(&Envelope::success("summarize", data));
    } else {
        println!("{}", data.summary);
        if !data.symbols.is_empty() {
            println!();
            println!("Top symbols:");
            for symbol in data.symbols.iter().take(8) {
                println!("  {}  {}:{}", symbol.kind, symbol.name, symbol.line);
            }
        }
    }

    Ok(())
}

fn summarize_project(ctx: &AppContext, json: bool) -> Result<()> {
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

    let ignore_list = crate::config::effective_ignore(&ctx.config);
    let files = crate::fs::walk::walk_with_ignore(&ctx.root, &ignore_list);
    let file_count = files.len();
    let important_files = ctx.config.important_files.clone();

    let latest_diagnostics = std::fs::read_to_string(ctx.root.join(".mb/logs/latest-check.summary.json"))
        .ok()
        .and_then(|content| serde_json::from_str::<serde_json::Value>(&content).ok());

    let index = summarize_index(&ctx.root);
    let mut notes = vec![format!("{project_type} with {file_count} tracked files")];
    if let Some(ref idx) = index {
        if idx.built {
            notes.push(format!(
                "index has {} chunks and {} symbols",
                idx.chunk_count, idx.symbol_count
            ));
        }
    }
    if let Some(ref diag) = latest_diagnostics {
        let errors = diag.get("errors").and_then(|v| v.as_u64()).unwrap_or(0);
        let warnings = diag.get("warnings").and_then(|v| v.as_u64()).unwrap_or(0);
        notes.push(format!("latest diagnostics: {errors} errors, {warnings} warnings"));
    }
    let summary = format!("Project summary: {}.", notes.join("; "));

    let data = ProjectSummaryData {
        mode: "project",
        project_type,
        main_language,
        file_count,
        important_files,
        latest_diagnostics,
        index,
        summary,
    };

    if json {
        output::print_json(&Envelope::success("summarize", data));
    } else {
        println!("{}", data.summary);
        if !data.important_files.is_empty() {
            println!();
            println!("Important files:");
            for file in &data.important_files {
                println!("  {file}");
            }
        }
        if let Some(ref index) = data.index {
            println!();
            println!(
                "Index: built={} files={} chunks={} symbols={}",
                index.built, index.file_count, index.chunk_count, index.symbol_count
            );
        }
        if let Some(ref diag) = data.latest_diagnostics {
            println!();
            println!("Latest diagnostics: {diag}");
        }
    }

    Ok(())
}

fn summarize_index(root: &Path) -> Option<ProjectIndexSummary> {
    let db_path = root.join(".mb/index.sqlite");
    if !db_path.exists() {
        return None;
    }
    let index = crate::index::sqlite::Index::new(db_path);
    let status = index.status().ok()?;
    Some(ProjectIndexSummary {
        built: status.built,
        file_count: status.file_count,
        chunk_count: status.chunk_count,
        symbol_count: status.symbol_count,
        stale_count: status.stale_count,
    })
}

fn kind_label(kind: FileKind) -> &'static str {
    match kind {
        FileKind::Rust => "rust",
        FileKind::Cpp => "cpp",
        FileKind::Build => "build",
        FileKind::Logs => "logs",
        FileKind::Docs => "docs",
        FileKind::Config => "config",
        FileKind::Other => "other",
    }
}
