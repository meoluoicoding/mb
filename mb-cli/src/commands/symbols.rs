use crate::app::AppContext;
use crate::output::{self, Envelope};
use anyhow::Result;
use regex::Regex;
use serde::Serialize;

#[derive(Serialize, Debug, Clone)]
pub struct RawSymbol {
    pub kind: String,
    pub name: String,
    pub path: String,
    pub line: usize,
    pub signature: Option<String>,
}

#[derive(Serialize)]
struct SymbolRecord {
    kind: String,
    name: String,
    path: String,
    line: usize,
}

#[derive(Serialize)]
struct SymbolsData {
    symbols: Vec<SymbolRecord>,
}

pub fn extract_raw_symbols(path: &str, content: &str) -> Vec<RawSymbol> {
    let mut symbols = Vec::new();
    let all_patterns = symbol_patterns();

    for (pattern, kind) in &all_patterns {
        if let Ok(re) = Regex::new(pattern) {
            for cap in re.captures_iter(content) {
                let name = cap.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
                if is_keyword(&name) {
                    continue;
                }
                let line = content[..cap.get(0).unwrap().start()]
                    .bytes()
                    .filter(|&b| b == b'\n')
                    .count()
                    + 1;
                let sig = cap.get(0).map(|m| m.as_str().to_string());
                symbols.push(RawSymbol {
                    kind: kind.to_string(),
                    name,
                    path: path.to_string(),
                    line,
                    signature: sig,
                });
            }
        }
    }

    symbols
}

fn extract_symbols(path: &str, content: &str) -> Vec<SymbolRecord> {
    extract_raw_symbols(path, content)
        .into_iter()
        .map(|s| SymbolRecord {
            kind: s.kind,
            name: s.name,
            path: s.path,
            line: s.line,
        })
        .collect()
}

pub fn symbol_patterns() -> Vec<(&'static str, &'static str)> {
    let rust_patterns: Vec<(&str, &str)> = vec![
        (r"(?m)^\s*(?:pub\s+)?(?:async\s+|unsafe\s+)?fn\s+(\w+)\s*[\(<]", "function"),
        (r"(?m)^\s*(?:pub\s+)?struct\s+(\w+)", "struct"),
        (r"(?m)^\s*(?:pub\s+)?enum\s+(\w+)", "enum"),
        (r"(?m)^\s*(?:pub\s+)?trait\s+(\w+)", "trait"),
        (r"(?m)^\s*(?:pub\s+)?impl\s+(?:<[^>]*>\s+)?(\w+)", "impl"),
        (r"(?m)^\s*(?:pub\s+)?mod\s+(\w+)", "module"),
        (r"(?m)^\s*(?:pub\s+)?type\s+(\w+)", "type"),
        (r"(?m)^\s*(?:pub\s+)?const\s+(\w+)", "const"),
        (r"(?m)^\s*(?:pub\s+)?static\s+(\w+)", "static"),
        (r"(?m)^\s*(?:pub\s+)?macro_rules!\s*(\w+)", "macro"),
    ];

    let cpp_patterns: Vec<(&str, &str)> = vec![
        (r"(?m)^\s*(?:class|struct)\s+(\w+)", "class"),
        (r"(?m)^\s*namespace\s+(\w+)", "namespace"),
        (r"(?m)^\s*(?:virtual\s+|static\s+|inline\s+|const\s+)?(?:[\w:]+(?:<[^>]*>)?\s+)+(\w+)\s*\([^)]*\)\s*(?:const\s*)?\{?\s*$", "function"),
        (r"(?m)^\s*(?:int|void|bool|char|double|float|size_t|auto|long|unsigned)\s+main\s*\(", "function"),
        (r"(?m)^\s*enum\s+(?:class\s+)?(\w+)", "enum"),
        (r"(?m)^\s*using\s+(\w+)\s*=*", "typedef"),
    ];

    rust_patterns.into_iter().chain(cpp_patterns).collect()
}

fn is_keyword(name: &str) -> bool {
    matches!(name, "if" | "for" | "while" | "switch" | "return" | "sizeof" | "alignof" | "decltype" | "static_cast" | "dynamic_cast" | "reinterpret_cast" | "const_cast")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_rust_symbols() {
        let content = r#"
fn main() {}
pub fn add(a: i32, b: i32) -> i32 { a + b }
struct Point { x: i32, y: i32 }
enum Color { Red, Green }
trait Drawable { fn draw(&self); }
impl Drawable for Point {}
"#;
        let symbols = extract_symbols("src/main.rs", content);
        assert!(symbols.iter().any(|s| s.kind == "function" && s.name == "main"));
        assert!(symbols.iter().any(|s| s.kind == "function" && s.name == "add"));
        assert!(symbols.iter().any(|s| s.kind == "struct" && s.name == "Point"));
        assert!(symbols.iter().any(|s| s.kind == "enum" && s.name == "Color"));
        assert!(symbols.iter().any(|s| s.kind == "trait" && s.name == "Drawable"));
    }

    #[test]
    fn extract_cpp_symbols_no_false_if() {
        let content = "int main() {\n    if (x > 0) return 1;\n}\nclass Game {};\n";
        let symbols = extract_symbols("main.cpp", content);
        assert!(symbols.iter().any(|s| s.name == "main"));
        assert!(symbols.iter().any(|s| s.name == "Game"));
        assert!(!symbols.iter().any(|s| s.name == "if"));
    }

    #[test]
    fn extract_rust_async_fn() {
        let content = "async fn fetch() {}\nunsafe fn danger() {}\n";
        let symbols = extract_symbols("lib.rs", content);
        assert!(symbols.iter().any(|s| s.name == "fetch"));
        assert!(symbols.iter().any(|s| s.name == "danger"));
    }
}

pub fn run(ctx: &AppContext, json: bool) -> Result<()> {
    let ignore_list = crate::config::effective_ignore(&ctx.config);
    let files = crate::fs::walk::walk_with_ignore(&ctx.root, &ignore_list);
    let mut all_symbols = Vec::new();

    for f in &files {
        if let Ok(content) = std::fs::read_to_string(f) {
            let path_str = ctx.strip_root(f);
            let symbols = extract_symbols(&path_str, &content);
            all_symbols.extend(symbols);
        }
    }

    // Deduplicate
    all_symbols.sort_by(|a, b| a.path.cmp(&b.path).then(a.line.cmp(&b.line)));
    all_symbols.dedup_by(|a, b| a.path == b.path && a.name == b.name && a.kind == b.kind);

    let data = SymbolsData {
        symbols: all_symbols,
    };

    if json {
        let envelope = Envelope::success("symbols", data);
        output::print_json(&envelope);
    } else {
        if data.symbols.is_empty() {
            println!("No symbols found.");
            return Ok(());
        }

        let mut last_kind = String::new();
        for s in &data.symbols {
            if s.kind != last_kind {
                if !last_kind.is_empty() {
                    println!();
                }
                last_kind = s.kind.clone();
            }
            println!("{}  {}  {}:{}", s.kind, s.name, s.path, s.line);
        }
    }

    Ok(())
}
