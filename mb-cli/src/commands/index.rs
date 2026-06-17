use crate::app::AppContext;
use crate::cli::{IndexAction, IndexArgs};
use crate::index::sqlite::Index;
use crate::output::{self, Envelope};
use anyhow::Result;
use serde::Serialize;

#[derive(Serialize)]
struct IndexStatusData {
    built: bool,
    file_count: usize,
    chunk_count: usize,
    symbol_count: usize,
    last_updated: Option<String>,
    stale_count: usize,
}

pub fn run(args: IndexArgs, ctx: &AppContext, json: bool) -> Result<()> {
    let db_path = ctx.root.join(".mb/index.sqlite");
    let index = Index::new(db_path);
    let ignore_list = crate::config::effective_ignore(&ctx.config);

    match args.action {
        IndexAction::Build => {
            index.build(&ctx.root, &ignore_list)?;
            let status = index.status()?;
            let data = IndexStatusData {
                built: status.built,
                file_count: status.file_count,
                chunk_count: status.chunk_count,
                symbol_count: status.symbol_count,
                last_updated: status.last_updated,
                stale_count: status.stale_count,
            };
            if json {
                let envelope = Envelope::success("index", data);
                output::print_json(&envelope);
            } else {
                println!("Index built:");
                println!("  files:   {}", data.file_count);
                println!("  chunks:  {}", data.chunk_count);
                println!("  symbols: {}", data.symbol_count);
            }
        }
        IndexAction::Update => {
            index.update(&ctx.root, &ignore_list)?;
            let status = index.status()?;
            let data = IndexStatusData {
                built: status.built,
                file_count: status.file_count,
                chunk_count: status.chunk_count,
                symbol_count: status.symbol_count,
                last_updated: status.last_updated,
                stale_count: status.stale_count,
            };
            if json {
                let envelope = Envelope::success("index", data);
                output::print_json(&envelope);
            } else {
                println!("Index updated:");
                println!("  files:   {}", data.file_count);
                println!("  chunks:  {}", data.chunk_count);
                println!("  symbols: {}", data.symbol_count);
            }
        }
        IndexAction::Status => {
            let status = index.status()?;
            let data = IndexStatusData {
                built: status.built,
                file_count: status.file_count,
                chunk_count: status.chunk_count,
                symbol_count: status.symbol_count,
                last_updated: status.last_updated,
                stale_count: status.stale_count,
            };
            if json {
                let envelope = Envelope::success("index", data);
                output::print_json(&envelope);
            } else {
                if !data.built {
                    println!("Index not yet built. Run 'mb index build' to create it.");
                } else {
                    println!("Index status:");
                    println!("  built:       {}", data.built);
                    println!("  files:       {}", data.file_count);
                    println!("  chunks:      {}", data.chunk_count);
                    println!("  symbols:     {}", data.symbol_count);
                    if let Some(ref ts) = data.last_updated {
                        println!("  updated:     {ts}");
                    }
                    if data.stale_count > 0 {
                        println!("  stale files: {}", data.stale_count);
                    }
                }
            }
        }
    }

    Ok(())
}
