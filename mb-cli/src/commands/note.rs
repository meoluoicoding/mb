use crate::app::AppContext;
use crate::cli::NoteArgs;
use crate::index::sqlite::Index;
use crate::output::{self, Envelope};
use anyhow::Result;
use serde::Serialize;

#[derive(Serialize)]
struct NoteData {
    id: i64,
    category: String,
    path: Option<String>,
    content: String,
    created_at: String,
}

pub fn run(args: NoteArgs, ctx: &AppContext, json: bool) -> Result<()> {
    let db_path = ctx.root.join(".mb/index.sqlite");
    let index = Index::new(db_path);
    let normalized_path = args.path.as_ref().map(|path| ctx.strip_root(&ctx.normalize_path(path)));
    let record = index.add_finding(&args.category, normalized_path.as_deref(), &args.content)?;

    let data = NoteData {
        id: record.id,
        category: record.category,
        path: record.path,
        content: record.content,
        created_at: record.created_at,
    };

    if json {
        output::print_json(&Envelope::success("note", data));
    } else {
        println!("Saved note #{} [{}]", data.id, data.category);
        if let Some(path) = &data.path {
            println!("Path: {path}");
        }
        println!("{}", data.content);
    }

    Ok(())
}
