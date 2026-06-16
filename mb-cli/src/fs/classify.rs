use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileKind {
    Rust,
    Cpp,
    Build,
    Logs,
    Docs,
    Config,
    Other,
}

pub fn classify(path: &Path) -> FileKind {
    let name = path.file_name().map(|n| n.to_string_lossy()).unwrap_or_default();

    // Check well-known build/config file names first
    match name.as_ref() {
        "Cargo.toml" | "Cargo.lock" => return FileKind::Build,
        "CMakeLists.txt" | "Makefile" => return FileKind::Build,
        "package.json" | "package-lock.json" => return FileKind::Build,
        _ => {}
    }

    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();

    match ext.as_str() {
        "rs" => FileKind::Rust,
        "cpp" | "cc" | "cxx" | "hpp" | "hh" | "h" => FileKind::Cpp,
        "log" | "jsonl" => FileKind::Logs,
        "md" | "txt" => FileKind::Docs,
        "toml" | "json" | "yaml" | "yml" => FileKind::Config,
        _ => FileKind::Other,
    }
}

#[allow(dead_code)]
pub fn classify_by_ext(kind: &str) -> Option<Vec<&'static str>> {
    match kind {
        "rust" => Some(vec!["rs"]),
        "cpp" => Some(vec!["cpp", "cc", "cxx", "hpp", "hh", "h"]),
        "build" => Some(vec!["toml", "lock"]),
        "logs" => Some(vec!["log", "jsonl"]),
        "docs" => Some(vec!["md", "txt"]),
        "config" => Some(vec!["toml", "json", "yaml", "yml"]),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn classify_rust_file() {
        assert_eq!(classify(&PathBuf::from("src/main.rs")), FileKind::Rust);
    }

    #[test]
    fn classify_cpp_files() {
        assert_eq!(classify(&PathBuf::from("main.cpp")), FileKind::Cpp);
        assert_eq!(classify(&PathBuf::from("main.cc")), FileKind::Cpp);
        assert_eq!(classify(&PathBuf::from("main.hpp")), FileKind::Cpp);
        assert_eq!(classify(&PathBuf::from("main.h")), FileKind::Cpp);
    }

    #[test]
    fn classify_build_files_take_precedence() {
        assert_eq!(classify(&PathBuf::from("Cargo.toml")), FileKind::Build);
        assert_eq!(classify(&PathBuf::from("CMakeLists.txt")), FileKind::Build);
        assert_eq!(classify(&PathBuf::from("package.json")), FileKind::Build);
        assert_eq!(classify(&PathBuf::from("Makefile")), FileKind::Build);
    }

    #[test]
    fn classify_config_files() {
        assert_eq!(classify(&PathBuf::from("mb.toml")), FileKind::Config);
        assert_eq!(classify(&PathBuf::from("settings.json")), FileKind::Config);
    }

    #[test]
    fn classify_logs_and_docs() {
        assert_eq!(classify(&PathBuf::from("app.log")), FileKind::Logs);
        assert_eq!(classify(&PathBuf::from("README.md")), FileKind::Docs);
    }

    #[test]
    fn classify_other() {
        assert_eq!(classify(&PathBuf::from("unknown.bin")), FileKind::Other);
    }

    #[test]
    fn classify_by_ext_lookup() {
        assert_eq!(classify_by_ext("rust"), Some(vec!["rs"]));
        assert_eq!(classify_by_ext("cpp"), Some(vec!["cpp", "cc", "cxx", "hpp", "hh", "h"]));
        assert!(classify_by_ext("unknown").is_none());
    }
}
