// SQLite index — Phase 3+
// Uses rusqlite with bundled SQLite for cross-platform support.

#[allow(dead_code)]
pub struct Index {
    pub path: std::path::PathBuf,
}

impl Index {
    #[allow(dead_code)]
    pub fn new(path: std::path::PathBuf) -> Self {
        Self { path }
    }

    #[allow(dead_code)]
    pub fn build(&self) -> anyhow::Result<()> {
        anyhow::bail!("SQLite index not yet implemented (Phase 3+)")
    }

    #[allow(dead_code)]
    pub fn update(&self) -> anyhow::Result<()> {
        anyhow::bail!("SQLite index update not yet implemented (Phase 3+)")
    }
}
