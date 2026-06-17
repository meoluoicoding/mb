use crate::app::AppContext;
use crate::cli::LogsArgs;
use crate::output::{self, Envelope};
use anyhow::Result;
use serde::Serialize;


#[derive(Serialize)]
struct LogRecord {
    path: String,
    modified: String,
    size: u64,
}

#[derive(Serialize)]
struct LogsData {
    logs: Vec<LogRecord>,
}

pub fn run(args: LogsArgs, ctx: &AppContext, json: bool) -> Result<()> {
    let ignore_list = crate::config::effective_ignore(&ctx.config);
    let files = crate::fs::walk::walk_with_ignore(&ctx.root, &ignore_list);

    let glob_matcher = args.glob.as_ref().map(|g| {
        globset::Glob::new(g)
            .map(|glob| glob.compile_matcher())
    }).transpose()?;

    let mut log_files: Vec<(std::time::SystemTime, u64, String)> = Vec::new();

    for f in &files {
        let ext = f.extension().and_then(|e| e.to_str()).unwrap_or("");
        if ext != "log" && ext != "jsonl" {
            continue;
        }

        if let Some(ref matcher) = glob_matcher {
            let relative = f.strip_prefix(&ctx.root).unwrap_or(f);
            let relative_str = relative.to_string_lossy().replace('\\', "/");
            if !matcher.is_match(relative_str.as_str()) {
                continue;
            }
        }

        if let Ok(meta) = f.metadata() {
            if let Ok(modified) = meta.modified() {
                let path_str = ctx.strip_root(f);
                log_files.push((modified, meta.len(), path_str));
            }
        }
    }

    // Sort by modified time descending
    log_files.sort_by(|a, b| b.0.cmp(&a.0));
    log_files.truncate(args.latest);

    let logs: Vec<LogRecord> = log_files
        .into_iter()
        .map(|(modified, size, path)| {
            let modified_str = format!("{:?}", modified);
            LogRecord {
                path,
                modified: modified_str,
                size,
            }
        })
        .collect();

    let data = LogsData { logs };

    if json {
        let envelope = Envelope::success("logs", data);
        output::print_json(&envelope);
    } else {
        if data.logs.is_empty() {
            println!("No log files found.");
            return Ok(());
        }
        for log in &data.logs {
            println!("{}  {}  {} bytes", log.modified, log.path, log.size);
        }
    }

    Ok(())
}
