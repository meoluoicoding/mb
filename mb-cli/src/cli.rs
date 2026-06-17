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
    Diff(DiffArgs),
    Note(NoteArgs),
    Recall(RecallArgs),
    Issue(IssueArgs),
    Pack(PackArgs),
    Summarize(SummarizeArgs),
    Index(IndexArgs),
    Search(SearchArgs),
}

#[derive(clap::Args)]
pub struct IndexArgs {
    #[command(subcommand)]
    pub action: IndexAction,
}

#[derive(Subcommand)]
pub enum IndexAction {
    Build,
    Update,
    Status,
}

#[derive(clap::Args)]
pub struct SearchArgs {
    pub query: String,

    #[arg(long, default_value = "10")]
    pub top: usize,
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

    #[arg(short = 'i', long)]
    pub ignore_case: bool,

    #[arg(long, default_value = "3")]
    pub context: usize,

    #[arg(long)]
    pub files_with_matches: bool,

    #[arg(long)]
    pub count: bool,

    #[arg(long)]
    pub limit: Option<usize>,

    #[arg(short = 't', long)]
    pub type_: Option<String>,

    #[arg(long)]
    pub sort: Option<String>,

    #[arg(short = 'r', long)]
    pub replace: Option<String>,

    #[arg(long = "depth", alias = "max-depth")]
    pub max_depth: Option<usize>,

    #[arg(long)]
    pub no_ignore: bool,

    #[arg(long)]
    pub hidden: bool,

    #[arg(long)]
    pub multiline: bool,

    #[arg(short = 'v', long)]
    pub invert_match: bool,

    #[arg(short = 'F', long)]
    pub fixed_strings: bool,

    #[arg(short = 'w', long)]
    pub word_regexp: bool,

    #[arg(short = 'B', long)]
    pub before_context: Option<usize>,

    #[arg(short = 'A', long)]
    pub after_context: Option<usize>,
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
pub struct DiffArgs {
    pub path: Option<String>,

    #[arg(long)]
    pub name_only: bool,

    #[arg(long)]
    pub staged: bool,

    #[arg(long, default_value = "200")]
    pub max_lines: usize,
}

#[derive(clap::Args)]
pub struct NoteArgs {
    pub content: String,

    #[arg(long, default_value = "general")]
    pub category: String,

    #[arg(long)]
    pub path: Option<String>,
}

#[derive(clap::Args)]
pub struct RecallArgs {
    pub query: String,

    #[arg(long, default_value = "8")]
    pub limit: usize,
}

#[derive(clap::Args)]
pub struct IssueArgs {
    pub query: String,

    #[arg(long, default_value = "6")]
    pub limit: usize,
}

#[derive(clap::Args)]
pub struct PackArgs {
    pub query: Option<String>,

    #[arg(long)]
    pub changed: bool,

    #[arg(long)]
    pub symbol: Option<String>,
}

#[derive(clap::Args)]
pub struct SummarizeArgs {
    pub path: Option<String>,
}
