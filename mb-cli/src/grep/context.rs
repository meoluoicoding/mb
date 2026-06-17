use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ContextLines {
    pub before: Vec<String>,
    pub after: Vec<String>,
}

impl ContextLines {
    #[allow(dead_code)]
    pub fn new(before: Vec<String>, after: Vec<String>) -> Self {
        Self { before, after }
    }
}
