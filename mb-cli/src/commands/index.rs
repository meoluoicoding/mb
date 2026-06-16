use crate::app::AppContext;
use crate::output::{self, Envelope};
use anyhow::Result;
use serde::Serialize;

#[derive(Serialize)]
#[allow(dead_code)]
struct IndexStatus {
    built: bool,
    message: String,
}

#[allow(dead_code)]
pub fn run(_ctx: &AppContext, json: bool) -> Result<()> {
    let data = IndexStatus {
        built: false,
        message: "SQLite index not yet implemented (Phase 3+)".to_string(),
    };

    if json {
        let envelope = Envelope::success("index", data);
        output::print_json(&envelope);
    } else {
        println!("{}", data.message);
    }

    Ok(())
}
