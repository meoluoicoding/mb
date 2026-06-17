use crate::app::AppContext;
use crate::cli::GrepArgs;
use crate::output::{self, Envelope};
use crate::grep::match_record::MatchRecord;
use crate::grep::engine::{self, GrepOptions};
use anyhow::Result;
use serde::Serialize;

#[derive(Serialize)]
struct GrepData {
    matches: Vec<MatchRecord>,
    total_matches: usize,
    files_scanned: usize,
}

pub fn run(args: GrepArgs, ctx: &AppContext, json: bool) -> Result<()> {
    let grep_opts = GrepOptions {
        multiline: args.multiline,
        invert_match: args.invert_match,
        replace: args.replace.clone(),
        context: args.context,
        before_context: args.before_context,
        after_context: args.after_context,
        files_with_matches: args.files_with_matches,
        count_only: args.count,
        max_matches: args.limit.unwrap_or(1000),
    };

    let matcher = engine::build_matcher(
        &args.pattern,
        args.fixed_strings,
        args.word_regexp,
        args.multiline,
        args.ignore_case,
    )?;

    let mut current_matches = 0usize;
    let mut results: Vec<MatchRecord> = Vec::new();
    let mut files_scanned = 0;
    let mut total_match_count = 0;
    let mut truncated = false;

    let search_paths: Vec<std::path::PathBuf> = if let Some(single_path) = &args.path {
        let p = ctx.normalize_path(single_path);
        if p.is_file() {
            vec![p]
        } else {
            Vec::new()
        }
    } else {
        let ignore_list = if args.no_ignore {
            Vec::new()
        } else {
            crate::config::effective_ignore(&ctx.config)
        };
        let walk_opts = crate::fs::walk::WalkOptions {
            hidden: args.hidden,
            no_ignore: args.no_ignore,
            max_depth: args.max_depth,
            extra_ignore: if args.no_ignore {
                vec![".git".to_string()]
            } else {
                ignore_list
            },
        };
        crate::fs::walk::walk_files_opts(&ctx.root, &walk_opts)
    };

    let glob_matcher = args.glob.as_ref().map(|g| {
        globset::Glob::new(g)
            .map(|glob| glob.compile_matcher())
    }).transpose()?;

    let type_exts: Option<Vec<&str>> = args.type_.as_ref().and_then(|t| {
        crate::fs::classify::classify_by_ext(&t.to_lowercase())
    });

    for path in &search_paths {
        if let Some(ref matcher) = glob_matcher {
            let relative = path.strip_prefix(&ctx.root).unwrap_or(path);
            let relative_str = relative.to_string_lossy().replace('\\', "/");
            if !matcher.is_match(relative_str.as_str()) {
                continue;
            }
        }

        if let Some(ref exts) = type_exts {
            if let Some(ext) = path.extension() {
                let ext_lower = ext.to_string_lossy().to_lowercase();
                if !exts.contains(&ext_lower.as_str()) {
                    continue;
                }
            } else {
                continue;
            }
        }

        if !path.is_file() {
            continue;
        }

        files_scanned += 1;
        let display_path = ctx.strip_root(path);

        match engine::search_file(
            path, &display_path, &matcher, &grep_opts,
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

    if let Some(ref sort_by) = args.sort {
        match sort_by.as_str() {
            "path" => results.sort_by(|a, b| a.path.cmp(&b.path)),
            _ => {}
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
            if let Some(ref before) = m.before {
                for line in before {
                    println!("{}-{}", m.path, line);
                }
            }
            if args.replace.is_some() {
                println!("{}:{}: {}", m.path, m.line, m.text);
            } else {
                println!("{}:{}:{}: {}", m.path, m.line, m.column, m.text);
            }
            if let Some(ref after) = m.after {
                for line in after {
                    println!("{}-{}", m.path, line);
                }
            }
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
