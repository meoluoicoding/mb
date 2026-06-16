use crate::app::AppContext;
use crate::cli::CountArgs;
use crate::output::{self, Envelope};
use anyhow::Result;
use serde::Serialize;
use std::path::Path;

#[derive(Serialize)]
struct CountData {
    path: String,
    lines: Option<usize>,
    bytes: u64,
    chars: Option<usize>,
}

#[derive(Serialize)]
struct CountSummary {
    files: Vec<CountData>,
    total_lines: usize,
    total_bytes: u64,
    total_chars: Option<usize>,
}

fn count_file(path: &Path, display_path: &str, count_chars: bool) -> Result<CountData, anyhow::Error> {
    let content = std::fs::read(path)?;
    let bytes = content.len() as u64;
    let lines = content.iter().filter(|&&b| b == b'\n').count();
    let chars = if count_chars {
        Some(String::from_utf8_lossy(&content).chars().count())
    } else {
        None
    };
    Ok(CountData {
        path: display_path.to_string(),
        lines: Some(lines),
        bytes,
        chars,
    })
}

pub fn run(args: CountArgs, ctx: &AppContext, json: bool) -> Result<()> {
    if let Some(path_str) = &args.path {
        let path = ctx.normalize_path(path_str);
        let display_path = ctx.strip_root(&path);
        let data = count_file(&path, &display_path, args.chars)?;

        if json {
            let envelope = Envelope::success("count", data);
            output::print_json(&envelope);
        } else {
            println!("{}", ctx.strip_root(&path));
            if args.lines || (!args.lines && !args.chars) {
                println!("  lines: {}", data.lines.unwrap_or(0));
            }
            println!("  bytes: {}", data.bytes);
            if args.chars {
                println!("  chars: {}", data.chars.unwrap_or(0));
            }
        }
    } else if let Some(glob_pattern) = &args.glob {
        let files = crate::fs::walk::walk_with_ignore(&ctx.root, &[]);
        let glob_matcher = globset::Glob::new(glob_pattern)
            .map_err(|e| anyhow::anyhow!("invalid glob: {e}"))?
            .compile_matcher();

        let mut results = Vec::new();
        for f in &files {
            let relative = f.strip_prefix(&ctx.root).unwrap_or(f);
            let relative_str = relative.to_string_lossy().replace('\\', "/");
            if glob_matcher.is_match(relative_str.as_str()) {
                if let Ok(data) = count_file(f, &relative_str, args.chars) {
                    results.push(data);
                }
            }
        }

        let total_lines: usize = results.iter().flat_map(|r| r.lines).sum();
        let total_bytes: u64 = results.iter().map(|r| r.bytes).sum();
        let total_chars = if args.chars {
            Some(results.iter().flat_map(|r| r.chars).sum())
        } else {
            None
        };

        let summary = CountSummary {
            files: results,
            total_lines,
            total_bytes,
            total_chars,
        };

        if json {
            let envelope = Envelope::success("count", summary);
            output::print_json(&envelope);
        } else {
            for f in &summary.files {
                println!("{}", f.path);
                println!("  lines: {}", f.lines.unwrap_or(0));
                println!("  bytes: {}", f.bytes);
                if let Some(c) = f.chars {
                    println!("  chars: {c}");
                }
            }
            println!("---");
            println!("total lines: {}", summary.total_lines);
            println!("total bytes: {}", summary.total_bytes);
            if let Some(c) = summary.total_chars {
                println!("total chars: {c}");
            }
        }
    } else {
        return Err(anyhow::anyhow!("provide a file path or --glob pattern"));
    }
    Ok(())
}
