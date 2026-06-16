use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "mb")]
#[command(about = "AI-friendly repo assistant CLI")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,

    #[arg(long, global = true)]
    pub json: bool,

    #[arg(long, global = true)]
    pub root: Option<String>,
}

#[derive(Subcommand)]
pub enum Command {
    Head(HeadArgs),
    Slice(SliceArgs),
    Around(AroundArgs),
    Count(CountArgs),
    Grep(GrepArgs),
    Files(FilesArgs),
    #[command(name = "context")]
    Context(ContextArgs),
    Ai(ContextArgs),
    Check(CheckArgs),
    Diagnose(DiagnoseArgs),
    #[command(name = "symbols")]
    Symbols(SymbolsArgs),
    Logs(LogsArgs),
    Pack(PackArgs),
}

#[derive(clap::Args)]
pub struct HeadArgs {
    pub path: String,

    #[arg(short = 'n', long, default_value = "50")]
    pub lines: usize,
}

#[derive(clap::Args)]
pub struct SliceArgs {
    pub path: String,

    #[arg(long)]
    pub from: usize,

    #[arg(long)]
    pub to: usize,

    #[arg(long)]
    pub force: bool,

    #[arg(long)]
    pub lossy: bool,
}

#[derive(clap::Args)]
pub struct AroundArgs {
    pub path: String,

    #[arg(long)]
    pub line: usize,

    #[arg(long, default_value = "40")]
    pub context: usize,
}

#[derive(clap::Args)]
pub struct CountArgs {
    pub path: Option<String>,

    #[arg(long)]
    pub glob: Option<String>,

    #[arg(long)]
    pub lines: bool,

    #[arg(long)]
    pub chars: bool,
}

#[derive(clap::Args)]
pub struct GrepArgs {
    pub pattern: String,
    pub path: Option<String>,

    #[arg(long)]
    pub glob: Option<String>,

    #[arg(long)]
    pub ignore_case: bool,

    #[arg(long, default_value = "3")]
    pub context: usize,

    #[arg(long)]
    pub files_with_matches: bool,

    #[arg(long)]
    pub count: bool,

    #[arg(long)]
    pub limit: Option<usize>,
}

#[derive(clap::Args)]
pub struct FilesArgs {
    #[arg(long)]
    pub kind: Option<String>,
}

#[derive(clap::Args)]
pub struct ContextArgs {}

#[derive(clap::Args)]
pub struct CheckArgs {
    #[arg(long)]
    pub fast: bool,

    #[arg(long)]
    pub full: bool,
}

#[derive(clap::Args)]
pub struct DiagnoseArgs {
    pub path: Option<String>,

    #[arg(long)]
    pub kind: Option<String>,
}

#[derive(clap::Args)]
pub struct SymbolsArgs {
    #[arg(long)]
    pub file: Option<String>,

    #[arg(long)]
    pub kind: Option<String>,
}

#[derive(clap::Args)]
pub struct LogsArgs {
    #[arg(long, default_value = "10")]
    pub latest: usize,

    #[arg(long)]
    pub glob: Option<String>,
}

#[derive(clap::Args)]
pub struct PackArgs {
    pub query: Option<String>,

    #[arg(long)]
    pub changed: bool,

    #[arg(long)]
    pub symbol: Option<String>,
}
