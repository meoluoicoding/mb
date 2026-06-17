use crate::config::Config;

#[allow(dead_code)]
pub fn get_rules(config: &Config) -> Vec<String> {
    config.rules.items.clone()
}
