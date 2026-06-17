use crate::app::AppContext;
use crate::cli::AroundArgs;
use crate::output::{self, Envelope, LineRecord};
use anyhow::Result;

pub fn run(args: AroundArgs, ctx: &AppContext, json: bool) -> Result<()> {
    let path = ctx.normalize_path(&args.path);
    match crate::fs::read::read_around(&path, args.line, args.context) {
        Ok((mut slice, _warnings)) => {
            // Mark target line
            for record in &mut slice.lines {
                if record.line == args.line {
                    record.target = Some(true);
                }
            }

            // Build JSON data
            #[derive(serde::Serialize)]
            struct AroundData {
                path: String,
                target_line: usize,
                from: usize,
                to: usize,
                lines: Vec<LineRecord>,
            }

            let path_str = ctx.strip_root(&path);
            let data = AroundData {
                path: path_str.clone(),
                target_line: args.line,
                from: slice.from,
                to: slice.to,
                lines: slice.lines.clone(),
            };

            if json {
                let envelope = Envelope::success("around", data);
                output::print_json(&envelope);
            } else {
                let path_str = ctx.strip_root(&path);
                println!("==> {path_str}:{}-{} target={}", slice.from, slice.to, args.line);
                for record in &slice.lines {
                    if record.target == Some(true) {
                        println!("> {:>4} | {}", record.line, record.text);
                    } else {
                        println!("  {:>4} | {}", record.line, record.text);
                    }
                }
            }
            Ok(())
        }
        Err(e) => {
            if json {
                let envelope: Envelope<()> = Envelope {
                    ok: false,
                    command: "around",
                    data: None,
                    error: Some(e),
                    warnings: Vec::new(),
                    truncated: false,
                    cost_hint: None,
                    freshness: None,
                    source: None,
                };
                output::print_json(&envelope);
                Ok(())
            } else {
                Err(e.into())
            }
        }
    }
}
