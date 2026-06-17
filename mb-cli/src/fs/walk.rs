use ignore::WalkBuilder;
use globset::GlobMatcher;
use std::path::Path;

pub struct WalkOptions {
    pub hidden: bool,
    pub no_ignore: bool,
    pub max_depth: Option<usize>,
    pub extra_ignore: Vec<String>,
}

impl Default for WalkOptions {
    fn default() -> Self {
        Self {
            hidden: false,
            no_ignore: false,
            max_depth: None,
            extra_ignore: Vec::new(),
        }
    }
}

#[allow(dead_code)]
pub fn walk_files(root: &Path) -> Vec<std::path::PathBuf> {
    walk_files_opts(root, &WalkOptions::default())
}

pub fn walk_files_opts(root: &Path, opts: &WalkOptions) -> Vec<std::path::PathBuf> {
    let mut builder = WalkBuilder::new(root);
    builder
        .hidden(opts.hidden)
        .git_ignore(!opts.no_ignore)
        .ignore(!opts.no_ignore)
        .git_global(!opts.no_ignore)
        .git_exclude(!opts.no_ignore);

    builder.max_depth(opts.max_depth);

    if !opts.extra_ignore.is_empty() {
        let root_clone = root.to_path_buf();
        let matchers: Vec<GlobMatcher> = opts.extra_ignore
            .iter()
            .filter_map(|pattern| globset::Glob::new(pattern).ok().map(|glob| glob.compile_matcher()))
            .collect();
        builder.filter_entry(move |entry| {
            let relative = entry.path().strip_prefix(&root_clone).unwrap_or(entry.path());
            !matches_ignore(relative, &matchers)
        });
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

pub fn walk_with_ignore(root: &Path, extra_ignore: &[String]) -> Vec<std::path::PathBuf> {
    walk_files_opts(root, &WalkOptions {
        extra_ignore: extra_ignore.to_vec(),
        ..Default::default()
    })
}

fn matches_ignore(path: &Path, matchers: &[GlobMatcher]) -> bool {
    let relative_str = path.to_string_lossy().replace('\\', "/");
    if relative_str.is_empty() {
        return false;
    }

    if matchers
        .iter()
        .any(|matcher| matcher.is_match(relative_str.as_str()))
    {
        return true;
    }

    path.components().any(|component| {
        let name = component.as_os_str().to_string_lossy();
        matchers.iter().any(|matcher| matcher.is_match(name.as_ref()))
    })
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
    fn walk_with_ignore_skips_nested_target_dirs() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join("target/debug/build")).unwrap();
        std::fs::create_dir_all(tmp.path().join("src")).unwrap();
        std::fs::write(tmp.path().join("src/main.rs"), "fn main() {}").unwrap();
        std::fs::write(
            tmp.path().join("target/debug/build/private.rs"),
            "fn generated() {}",
        )
        .unwrap();

        let files = walk_with_ignore(tmp.path(), &["target".to_string()]);
        let relative: Vec<String> = files
            .iter()
            .map(|p| {
                p.strip_prefix(tmp.path())
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/")
            })
            .collect();

        assert!(relative.contains(&"src/main.rs".to_string()));
        assert!(!relative.iter().any(|path| path.starts_with("target/")));
    }

    #[test]
    fn walk_with_ignore_skips_globbed_build_dirs() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join("cmake-build-debug")).unwrap();
        std::fs::write(tmp.path().join("cmake-build-debug/out.txt"), "x").unwrap();
        std::fs::write(tmp.path().join("keep.txt"), "y").unwrap();

        let files = walk_with_ignore(tmp.path(), &["cmake-build-*".to_string()]);
        let names: Vec<String> = files
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();

        assert!(names.contains(&"keep.txt".to_string()));
        assert!(!names.contains(&"out.txt".to_string()));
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
