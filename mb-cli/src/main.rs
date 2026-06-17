mod cli;
mod app;
mod config;
mod output;
mod error;
mod commands;
mod fs;
mod grep;
mod diagnostics;
mod project;
mod index;

use clap::Parser;

fn main() {
    let cli = cli::Cli::parse();
    match app::run(cli) {
        Ok(()) => {},
        Err(e) => {
            eprintln!("mb: error: {e}");
            std::process::exit(1);
        }
    }
}
