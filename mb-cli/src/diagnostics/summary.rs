use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct DiagnosticSummary {
    pub errors: usize,
    pub warnings: usize,
}

impl DiagnosticSummary {
    #[allow(dead_code)]
    pub fn new(errors: usize, warnings: usize) -> Self {
        Self { errors, warnings }
    }
}
