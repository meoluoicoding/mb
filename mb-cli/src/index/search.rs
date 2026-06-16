// FTS5 search — Phase 3+
#[allow(dead_code)]
pub struct SearchResult {
    pub path: String,
    pub line_start: usize,
    pub line_end: usize,
    pub score: f64,
    pub snippet: String,
}
