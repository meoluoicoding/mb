use crate::app::AppContext;
use crate::cli::SearchArgs;
use crate::index::sqlite::Index;
use crate::output::{self, Envelope};
use anyhow::Result;
use serde::Serialize;

#[derive(Serialize)]
struct SearchData {
    query: String,
    results: Vec<crate::index::search::SearchResult>,
}

pub fn run(args: SearchArgs, ctx: &AppContext, json: bool) -> Result<()> {
    let db_path = ctx.root.join(".mb/index.sqlite");

    if !db_path.exists() {
        if json {
            let data = SearchData {
                query: args.query.clone(),
                results: Vec::new(),
            };
            let envelope = Envelope::success("search", data)
                .with_warnings(vec!["Index not built. Run 'mb index build' first.".to_string()]);
            output::print_json(&envelope);
        } else {
            println!("Index not built. Run 'mb index build' first.");
        }
        return Ok(());
    }

    let index = Index::new(db_path);
    let results = index.search(&args.query, args.top)?;

    let data = SearchData {
        query: args.query.clone(),
        results,
    };

    if json {
        let envelope = Envelope::success("search", data);
        output::print_json(&envelope);
    } else {
        if data.results.is_empty() {
            println!("No results found for: {}", data.query);
            return Ok(());
        }

        for (i, result) in data.results.iter().enumerate() {
            println!(
                "{}) {}:{}-{} score={:.1}",
                i + 1,
                result.path,
                result.line_start,
                result.line_end,
                result.score
            );
            if let Some(ref sym) = result.symbol_name {
                println!("   {}", sym);
            }
            let snippet = result.snippet.replace("<b>", "").replace("</b>", "");
            if !snippet.is_empty() {
                println!("   {}", snippet);
            }
        }
    }

    Ok(())
}
