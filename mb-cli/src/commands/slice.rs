use crate::app::AppContext;
use crate::cli::SliceArgs;
use crate::output::{self, Envelope};
use anyhow::Result;

pub fn run(args: SliceArgs, ctx: &AppContext, json: bool) -> Result<()> {
    let path = ctx.normalize_path(&args.path);
    match crate::fs::read::read_slice(&path, args.from, args.to, args.force, args.lossy) {
        Ok((slice, warnings)) => {
            if json {
                let envelope = Envelope::success("slice", slice).with_warnings(warnings);
                output::print_json(&envelope);
            } else {
                let path_str = ctx.strip_root(&path);
                output::print_header(&path_str, slice.from, slice.to);
                output::print_lines(&slice.lines);
                for w in &warnings {
                    eprintln!("warning: {w}");
                }
            }
            Ok(())
        }
        Err(e) => {
            if json {
                let envelope: Envelope<()> = Envelope {
                    ok: false,
                    command: "slice",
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
