use crate::app::AppContext;
use crate::cli::GrepArgs;
use crate::output::{self, Envelope};
use crate::grep::match_record::MatchRecord;
use anyhow::Result;
use serde::Serialize;

#[derive(Serialize)]
struct GrepData {
    matches: Vec<MatchRecord>,
    total_matches: usize,
    files_scanned: usize,
}

pub fn run(args: GrepArgs, ctx: &AppContext, json: bool) -> Result<()> {
    let mut re_builder = regex::RegexBuilder::new(&args.pattern);
    if args.ignore_case {
        re_builder.case_insensitive(true);
    }
    let re = re_builder.build()?;

    let max_limit = args.limit.unwrap_or(1000);
    let mut current_matches = 0usize;
    let mut results: Vec<MatchRecord> = Vec::new();
    let mut files_scanned = 0;
    let mut total_match_count = 0;
    let mut truncated = false;

    // Determine search target
    let search_paths: Vec<std::path::PathBuf> = if let Some(single_path) = &args.path {
        let p = ctx.normalize_path(single_path);
        if p.is_file() {
            vec![p]
        } else {
            Vec::new()
        }
    } else {
        let mut ignore_list = crate::config::default_ignore();
        ignore_list.extend(ctx.config.ignore.clone());
        crate::fs::walk::walk_with_ignore(&ctx.root, &ignore_list)
    };

    let glob_matcher = args.glob.as_ref().map(|g| {
        globset::Glob::new(g)
            .map(|glob| glob.compile_matcher())
    }).transpose()?;

    for path in &search_paths {
        // Apply glob filter if set
        if let Some(ref matcher) = glob_matcher {
            let relative = path.strip_prefix(&ctx.root).unwrap_or(path);
            let relative_str = relative.to_string_lossy().replace('\\', "/");
            if !matcher.is_match(relative_str.as_str()) {
                continue;
            }
        }

        if !path.is_file() {
            continue;
        }

        files_scanned += 1;
        let display_path = ctx.strip_root(path);

        match crate::grep::engine::search_file(
            path, &display_path, &re, args.context, max_limit,
            args.files_with_matches, args.count,
            &mut results, &mut current_matches,
        ) {
            Ok((truc, count)) => {
                total_match_count += count;
                if truc {
                    truncated = true;
                    break;
                }
            }
            Err(_) => continue,
        }

        if args.files_with_matches && !results.is_empty() {
            break;
        }
    }

    if args.files_with_matches {
        if json {
            let data = GrepData {
                matches: results.clone(),
                total_matches: total_match_count,
                files_scanned,
            };
            let envelope = Envelope::success("grep", data);
            output::print_json(&envelope);
        } else {
            for m in &results {
                println!("{}", m.path);
            }
        }
        return Ok(());
    }

    if args.count {
        if json {
            let data: serde_json::Value = serde_json::json!({
                "total_matches": total_match_count,
                "files_scanned": files_scanned
            });
            let envelope = Envelope::success("grep", data);
            output::print_json(&envelope);
        } else {
            println!("{total_match_count}");
        }
        return Ok(());
    }

    if json {
        let data = GrepData {
            matches: results,
            total_matches: total_match_count,
            files_scanned,
        };
        let mut envelope = Envelope::success("grep", data);
        if truncated {
            envelope = envelope.truncated();
        }
        output::print_json(&envelope);
    } else {
        for m in &results {
            println!("{}:{}:{}: {}", m.path, m.line, m.column, m.text);
        }
        if !results.is_empty() {
            println!("---");
            println!("{total_match_count} match(es) in {files_scanned} file(s)");
        }
        if truncated {
            eprintln!("warning: output limit reached; use --limit to raise cap");
        }
    }

    if total_match_count == 0 {
        std::process::exit(3);
    }

    Ok(())
}
