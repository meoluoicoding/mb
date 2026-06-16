use ignore::WalkBuilder;
use std::path::Path;

pub fn walk_files(root: &Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    let walker = WalkBuilder::new(root)
        .hidden(false)
        .git_ignore(true)
        .build();
    for entry in walker {
        if let Ok(entry) = entry {
            if entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
                files.push(entry.path().to_path_buf());
            }
        }
    }
    files
}

pub fn walk_with_ignore(root: &Path, extra_ignore: &[String]) -> Vec<std::path::PathBuf> {
    if extra_ignore.is_empty() {
        return walk_files(root);
    }
    let mut builder = WalkBuilder::new(root);
    builder.hidden(false).git_ignore(true);
    for pattern in extra_ignore {
        if let Ok(glob) = globset::Glob::new(pattern).map(|g| g.compile_matcher()) {
            let root_clone = root.to_path_buf();
            builder.filter_entry(move |entry| {
                let relative = entry.path().strip_prefix(&root_clone).unwrap_or(entry.path());
                let relative_str = relative.to_string_lossy().replace('\\', "/");
                !glob.is_match(relative_str.as_str())
            });
        }
    }
    let mut files = Vec::new();
    for entry in builder.build() {
        if let Ok(entry) = entry {
            if entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
                files.push(entry.path().to_path_buf());
            }
        }
    }
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walk_files_finds_files() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(tmp.path().join("a.txt"), "a").unwrap();
        std::fs::write(tmp.path().join("b.txt"), "b").unwrap();
        std::fs::create_dir(tmp.path().join("sub")).unwrap();
        std::fs::write(tmp.path().join("sub/c.txt"), "c").unwrap();

        let files = walk_files(tmp.path());
        let mut names: Vec<String> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        names.sort();
        assert_eq!(names, vec!["a.txt", "b.txt", "c.txt"]);
    }

    #[test]
    fn walk_with_ignore_skips_patterns() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(tmp.path().join("keep.txt"), "a").unwrap();
        std::fs::create_dir(tmp.path().join("skip")).unwrap();
        std::fs::write(tmp.path().join("skip/ignored.txt"), "b").unwrap();

        let files = walk_with_ignore(tmp.path(), &["skip".to_string()]);
        let names: Vec<String> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert!(names.contains(&"keep.txt".to_string()));
        assert!(!names.contains(&"ignored.txt".to_string()));
    }

    #[test]
    fn walk_with_ignore_empty_list_same_as_walk_files() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(tmp.path().join("x.txt"), "x").unwrap();

        let a = walk_files(tmp.path());
        let b = walk_with_ignore(tmp.path(), &[]);
        assert_eq!(a.len(), b.len());
    }
}
