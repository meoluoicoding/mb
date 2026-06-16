use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub enum ProjectType {
    Rust,
    Cpp,
    Node,
    Unknown,
}

#[allow(dead_code)]
pub fn detect_project(root: &Path) -> ProjectType {
    if root.join("Cargo.toml").exists() {
        ProjectType::Rust
    } else if root.join("CMakeLists.txt").exists() {
        ProjectType::Cpp
    } else if root.join("package.json").exists() {
        ProjectType::Node
    } else {
        ProjectType::Unknown
    }
}

#[allow(dead_code)]
pub fn detect_language(root: &Path) -> &'static str {
    match detect_project(root) {
        ProjectType::Rust => "Rust",
        ProjectType::Cpp => "C++",
        ProjectType::Node => "JavaScript/TypeScript",
        ProjectType::Unknown => "unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_rust_project() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::File::create(tmp.path().join("Cargo.toml")).unwrap();
        assert_eq!(detect_project(tmp.path()), ProjectType::Rust);
        assert_eq!(detect_language(tmp.path()), "Rust");
    }

    #[test]
    fn detect_cpp_project() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::File::create(tmp.path().join("CMakeLists.txt")).unwrap();
        assert_eq!(detect_project(tmp.path()), ProjectType::Cpp);
    }

    #[test]
    fn detect_node_project() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::File::create(tmp.path().join("package.json")).unwrap();
        assert_eq!(detect_project(tmp.path()), ProjectType::Node);
    }

    #[test]
    fn detect_unknown_project() {
        let tmp = tempfile::tempdir().unwrap();
        assert_eq!(detect_project(tmp.path()), ProjectType::Unknown);
    }
}
