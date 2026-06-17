use crate::app::AppContext;
use crate::cli::RecallArgs;
use crate::index::sqlite::Index;
use crate::output::{self, Envelope};
use anyhow::Result;
use serde::Serialize;

#[derive(Serialize)]
struct RecallData {
    query: String,
    findings: Vec<crate::index::sqlite::FindingRecord>,
}

pub fn run(args: RecallArgs, ctx: &AppContext, json: bool) -> Result<()> {
    let db_path = ctx.root.join(".mb/index.sqlite");
    let index = Index::new(db_path);
    let findings = index.recall_findings(&args.query, args.limit)?;
    let data = RecallData {
        query: args.query,
        findings,
    };

    if json {
        output::print_json(&Envelope::success("recall", data));
    } else if data.findings.is_empty() {
        println!("No memory hits for: {}", data.query);
    } else {
        for finding in &data.findings {
            println!("#{} [{}] {}", finding.id, finding.category, finding.created_at);
            if let Some(path) = &finding.path {
                println!("  path: {path}");
            }
            println!("  {}", finding.content);
        }
    }

    Ok(())
}
