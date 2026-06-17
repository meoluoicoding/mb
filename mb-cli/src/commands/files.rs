use crate::app::AppContext;
use crate::cli::FilesArgs;
use crate::fs::classify::{self, FileKind};
use crate::output::{self, Envelope};
use anyhow::Result;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize, Default)]
struct FilesData {
    rust: Vec<String>,
    cpp: Vec<String>,
    build: Vec<String>,
    logs: Vec<String>,
    docs: Vec<String>,
    config: Vec<String>,
    other: Vec<String>,
}

pub fn run(args: FilesArgs, ctx: &AppContext, json: bool) -> Result<()> {
    let ignore_list = crate::config::effective_ignore(&ctx.config);
    let files = crate::fs::walk::walk_with_ignore(&ctx.root, &ignore_list);
    let mut data = FilesData::default();

    for f in &files {
        let relative = ctx.strip_root(f);
        let kind = classify::classify(f);

        if let Some(ref filter_kind) = args.kind {
            let kind_str = match kind {
                FileKind::Rust => "rust",
                FileKind::Cpp => "cpp",
                FileKind::Build => "build",
                FileKind::Logs => "logs",
                FileKind::Docs => "docs",
                FileKind::Config => "config",
                FileKind::Other => "other",
            };
            if kind_str != filter_kind {
                continue;
            }
        }

        match kind {
            FileKind::Rust => data.rust.push(relative),
            FileKind::Cpp => data.cpp.push(relative),
            FileKind::Build => data.build.push(relative),
            FileKind::Logs => data.logs.push(relative),
            FileKind::Docs => data.docs.push(relative),
            FileKind::Config => data.config.push(relative),
            FileKind::Other => data.other.push(relative),
        }
    }

    if json {
        let envelope = Envelope::success("files", data);
        output::print_json(&envelope);
    } else {
        let kind_map: BTreeMap<&str, &[String]> = BTreeMap::from([
            ("rust", data.rust.as_slice()),
            ("cpp", data.cpp.as_slice()),
            ("build", data.build.as_slice()),
            ("logs", data.logs.as_slice()),
            ("docs", data.docs.as_slice()),
            ("config", data.config.as_slice()),
            ("other", data.other.as_slice()),
        ]);

        for (kind, files_list) in &kind_map {
            if !files_list.is_empty() {
                println!("{kind}:");
                for f in *files_list {
                    println!("  {f}");
                }
            }
        }
    }

    Ok(())
}
