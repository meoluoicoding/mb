use crate::app::AppContext;
use crate::output::{self, Envelope};
use anyhow::Result;
use serde::Serialize;

#[derive(Serialize)]
struct ContextData {
    project_type: String,
    main_language: String,
    important_files: Vec<String>,
    ignore: Vec<String>,
    rules: Vec<String>,
}

pub fn run(ctx: &AppContext, json: bool) -> Result<()> {
    let config = &ctx.config;

    // Try to detect project type if not in config
    let project_type = if config.project_type.is_empty() {
        if ctx.root.join("Cargo.toml").exists() {
            "Rust project"
        } else if ctx.root.join("CMakeLists.txt").exists() {
            "C++ project"
        } else if ctx.root.join("package.json").exists() {
            "Node project"
        } else {
            "unknown"
        }
        .to_string()
    } else {
        config.project_type.clone()
    };

    let main_language = if config.main_language.is_empty() {
        if ctx.root.join("Cargo.toml").exists() {
            "Rust"
        } else if ctx.root.join("CMakeLists.txt").exists() {
            "C++"
        } else if ctx.root.join("package.json").exists() {
            "JavaScript/TypeScript"
        } else {
            "unknown"
        }
        .to_string()
    } else {
        config.main_language.clone()
    };

    let mut ignore = crate::config::default_ignore();
    ignore.extend(config.ignore.clone());
    ignore.sort();
    ignore.dedup();

    if json {
        let data = ContextData {
            project_type,
            main_language,
            important_files: config.important_files.clone(),
            ignore,
            rules: config.rules.items.clone(),
        };
        let envelope = Envelope::success("context", data);
        output::print_json(&envelope);
    } else {
        println!("Project type: {project_type}");
        println!("Main language: {main_language}");
        println!();
        if !config.important_files.is_empty() {
            println!("Important files:");
            for f in &config.important_files {
                println!("  - {f}");
            }
            println!();
        }
        if !config.rules.items.is_empty() {
            println!("Rules:");
            for rule in &config.rules.items {
                println!("  - {rule}");
            }
            println!();
        }
        println!("Useful commands:");
        println!("  - mb grep \"pattern\" --glob \"**/*.rs\"");
        println!("  - mb around <file> --line <n> --context 40");
        println!("  - mb check --fast");
        println!("  - mb diagnose");
        println!();
        println!("Ignore folders:");
        for i in &ignore {
            println!("  - {i}");
        }
    }

    Ok(())
}
