use crate::config::Config;

#[allow(dead_code)]
pub fn get_important_files(config: &Config) -> Vec<String> {
    config.important_files.clone()
}
