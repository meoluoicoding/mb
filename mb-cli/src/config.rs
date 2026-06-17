use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Default, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub project_type: String,
    #[serde(default)]
    pub main_language: String,
    #[serde(default)]
    pub important_files: Vec<String>,
    #[serde(default)]
    pub ignore: Vec<String>,
    #[serde(default)]
    pub rules: RulesSection,
    #[serde(default)]
    pub commands: CommandsSection,
}

#[derive(Debug, Default, Deserialize)]
pub struct RulesSection {
    #[serde(default)]
    pub items: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct CommandsSection {
    #[serde(default)]
    pub check_fast: Option<String>,
    #[serde(default)]
    pub check_full: Option<String>,
    #[allow(dead_code)]
    #[serde(default)]
    pub build: Option<String>,
    #[allow(dead_code)]
    #[serde(default)]
    pub test: Option<String>,
    #[allow(dead_code)]
    #[serde(default)]
    pub run: Option<String>,
}

pub fn load_config(root: &Path) -> Config {
    let config_path = root.join("mb.toml");
    if !config_path.exists() {
        return Config::default();
    }
    let content = match std::fs::read_to_string(&config_path) {
        Ok(c) => c,
        Err(_) => return Config::default(),
    };
    toml::from_str(&content).unwrap_or_default()
}

pub fn default_ignore() -> Vec<String> {
    vec![
        ".git".to_string(),
        "target".to_string(),
        "build".to_string(),
        "cmake-build-*".to_string(),
        "node_modules".to_string(),
        "dist".to_string(),
        "out".to_string(),
        ".mb".to_string(),
    ]
}

pub fn effective_ignore(config: &Config) -> Vec<String> {
    let mut ignore = default_ignore();
    ignore.extend(config.ignore.clone());
    ignore.sort();
    ignore.dedup();
    ignore
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn default_ignore_includes_common_dirs() {
        let ignore = default_ignore();
        assert!(ignore.contains(&".git".to_string()));
        assert!(ignore.contains(&"target".to_string()));
        assert!(ignore.contains(&"node_modules".to_string()));
    }

    #[test]
    fn load_config_missing_returns_default() {
        let tmp = tempfile::tempdir().unwrap();
        let cfg = load_config(tmp.path());
        assert!(cfg.project_type.is_empty());
        assert!(cfg.important_files.is_empty());
    }

    #[test]
    fn load_config_parses_toml() {
        let tmp = tempfile::tempdir().unwrap();
        let mut file = std::fs::File::create(tmp.path().join("mb.toml")).unwrap();
        file.write_all(
            br#"project_type = "bot"
main_language = "Rust"
important_files = ["src/main.rs"]

[rules]
items = ["rule one"]

[commands]
check_fast = "cargo check"
"#,
        )
        .unwrap();

        let cfg = load_config(tmp.path());
        assert_eq!(cfg.project_type, "bot");
        assert_eq!(cfg.main_language, "Rust");
        assert_eq!(cfg.important_files, vec!["src/main.rs"]);
        assert_eq!(cfg.rules.items, vec!["rule one"]);
        assert_eq!(cfg.commands.check_fast, Some("cargo check".to_string()));
    }

    #[test]
    fn load_config_invalid_toml_returns_default() {
        let tmp = tempfile::tempdir().unwrap();
        let mut file = std::fs::File::create(tmp.path().join("mb.toml")).unwrap();
        file.write_all(b"this is not valid toml [[").unwrap();

        let cfg = load_config(tmp.path());
        assert!(cfg.project_type.is_empty());
    }

    #[test]
    fn effective_ignore_merges_and_dedups() {
        let cfg = Config {
            ignore: vec!["target".to_string(), "custom".to_string()],
            ..Default::default()
        };

        let ignore = effective_ignore(&cfg);
        assert!(ignore.contains(&".git".to_string()));
        assert!(ignore.contains(&"target".to_string()));
        assert!(ignore.contains(&"custom".to_string()));
        assert_eq!(ignore.iter().filter(|item| *item == "target").count(), 1);
    }
}
