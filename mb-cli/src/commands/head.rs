use crate::app::AppContext;
use crate::cli::HeadArgs;
use crate::output::{self, Envelope};
use anyhow::Result;

pub fn run(args: HeadArgs, ctx: &AppContext, json: bool) -> Result<()> {
    let path = ctx.normalize_path(&args.path);
    match crate::fs::read::read_head(&path, args.lines, false) {
        Ok(slice) => {
            if json {
                let envelope = Envelope::success("head", slice);
                output::print_json(&envelope);
            } else {
                let path_str = ctx.strip_root(&path);
                output::print_header(&path_str, slice.from, slice.to);
                output::print_lines(&slice.lines);
                if let Some(total) = slice.total_lines {
                    if total > slice.to {
                        println!("... (showing first {} lines of {total})", slice.lines.len());
                    }
                }
            }
            Ok(())
        }
        Err(e) => {
            if json {
                let envelope: Envelope<()> = Envelope {
                    ok: false,
                    command: "head",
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
