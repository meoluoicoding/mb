use crate::cli::{Cli, Command};
use crate::config;
use anyhow::Result;
use std::path::{Path, PathBuf};

pub struct AppContext {
    pub root: PathBuf,
    pub config: config::Config,
}

impl AppContext {
    pub fn from_cli(cli: &Cli) -> Self {
        let root = cli
            .root
            .as_ref()
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
        let config = config::load_config(&root);
        Self { root, config }
    }

    pub fn normalize_path(&self, path: &str) -> PathBuf {
        let path = path.replace('\\', "/");
        let p = PathBuf::from(&path);
        if p.is_absolute() {
            p
        } else {
            self.root.join(&path)
        }
    }

    pub fn strip_root<'a>(&self, path: &'a Path) -> String {
        path.strip_prefix(&self.root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/")
    }
}

pub fn run(cli: Cli) -> Result<()> {
    let ctx = AppContext::from_cli(&cli);
    let json = cli.json;

    match cli.command {
        Command::Head(args) => crate::commands::head::run(args, &ctx, json),
        Command::Slice(args) => crate::commands::slice::run(args, &ctx, json),
        Command::Around(args) => crate::commands::around::run(args, &ctx, json),
        Command::Count(args) => crate::commands::count::run(args, &ctx, json),
        Command::Grep(args) => crate::commands::grep::run(args, &ctx, json),
        Command::Files(args) => crate::commands::files::run(args, &ctx, json),
        Command::Context(_) | Command::Ai(_) => crate::commands::context::run(&ctx, json),
        Command::Check(args) => crate::commands::check::run(args, &ctx, json),
        Command::Diagnose(args) => crate::commands::diagnose::run(args, &ctx, json),
        Command::Symbols(_) => crate::commands::symbols::run(&ctx, json),
        Command::Logs(args) => crate::commands::logs::run(args, &ctx, json),
        Command::Diff(args) => crate::commands::diff::run(args, &ctx, json),
        Command::Note(args) => crate::commands::note::run(args, &ctx, json),
        Command::Recall(args) => crate::commands::recall::run(args, &ctx, json),
        Command::Issue(args) => crate::commands::issue::run(args, &ctx, json),
        Command::Pack(args) => crate::commands::pack::run(args, &ctx, json),
        Command::Summarize(args) => crate::commands::summarize::run(args, &ctx, json),
        Command::Index(args) => crate::commands::index::run(args, &ctx, json),
        Command::Search(args) => crate::commands::search::run(args, &ctx, json),
    }
}
