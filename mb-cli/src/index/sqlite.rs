use crate::fs::classify::{classify, FileKind};
use crate::index::schema;
use anyhow::Result;
use rusqlite::Connection;
use serde::Serialize;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

pub struct Index {
    db_path: PathBuf,
}

#[derive(Debug, Serialize)]
pub struct IndexStatus {
    pub built: bool,
    pub file_count: usize,
    pub chunk_count: usize,
    pub symbol_count: usize,
    pub last_updated: Option<String>,
    pub stale_count: usize,
}

#[derive(Debug, Serialize, Clone)]
pub struct FindingRecord {
    pub id: i64,
    pub category: String,
    pub path: Option<String>,
    pub content: String,
    pub created_at: String,
}

impl Index {
    pub fn new(db_path: PathBuf) -> Self {
        Self { db_path }
    }

    fn open(&self) -> Result<Connection> {
        if let Some(parent) = self.db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(&self.db_path)?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;")?;
        Ok(conn)
    }

    pub fn build(&self, root: &Path, ignore_list: &[String]) -> Result<()> {
        let conn = self.open()?;
        schema::create_tables(&conn)?;

        // Clear existing data
        conn.execute_batch(
            "DELETE FROM files; DELETE FROM symbols; DELETE FROM chunks;
             DELETE FROM chunks_fts; DELETE FROM diagnostics_cache;",
        )?;

        let files = crate::fs::walk::walk_with_ignore(root, ignore_list);
        let now = chrono_now();

        for f in &files {
            if let Err(e) = self.index_file(&conn, root, f) {
                tracing_err(&e, f);
            }
        }

        // Update FTS index
        conn.execute(
            "INSERT INTO chunks_fts(chunks_fts) VALUES('rebuild')",
            [],
        )?;

        // Store last updated
        Self::store_meta(&conn, "last_updated", &now)?;

        Ok(())
    }

    fn index_file(&self, conn: &Connection, root: &Path, path: &Path) -> Result<()> {
        let meta = match std::fs::metadata(path) {
            Ok(m) => m,
            Err(_) => return Ok(()),
        };

        let size = meta.len() as i64;
        let mtime = file_mtime(&meta);
        let kind = format!("{:?}", classify(path));
        let language = detect_language(path);

        let rel = path.strip_prefix(root).unwrap_or(path);
        let rel_str = rel.to_string_lossy().replace('\\', "/");

        // Read content for chunking and hashing
        let content = match std::fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => {
                match std::fs::read(path) {
                    Ok(bytes) => String::from_utf8_lossy(&bytes).to_string(),
                    Err(_) => return Ok(()),
                }
            }
        };

        let hash = Some(compute_hash(&content));

        conn.execute(
            "INSERT OR REPLACE INTO files (path, kind, language, size, mtime, hash) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![rel_str, kind, language, size, mtime, hash],
        )?;

        // Extract symbols
        let symbols = crate::commands::symbols::extract_raw_symbols(&rel_str, &content);

        // Insert symbols
        for sym in &symbols {
            conn.execute(
                "INSERT INTO symbols (name, kind, path, line, signature) VALUES (?1, ?2, ?3, ?4, ?5)",
                rusqlite::params![sym.name, sym.kind, rel_str, sym.line as i64, sym.signature],
            )?;
        }

        // Delete old chunks for this file
        conn.execute("DELETE FROM chunks WHERE path = ?1", [&rel_str])?;

        // Chunk the file
        let chunks = chunk_file(&rel_str, &content, &symbols);
        for chunk in &chunks {
            conn.execute(
                "INSERT INTO chunks (path, line_start, line_end, symbol_name, token_estimate, content) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                rusqlite::params![
                    chunk.path,
                    chunk.line_start as i64,
                    chunk.line_end as i64,
                    chunk.symbol_name,
                    chunk.token_estimate as i64,
                    chunk.content,
                ],
            )?;
        }

        Ok(())
    }

    pub fn update(&self, root: &Path, ignore_list: &[String]) -> Result<()> {
        let conn = self.open()?;
        schema::create_tables(&conn)?;

        let files = crate::fs::walk::walk_with_ignore(root, ignore_list);
        let now = chrono_now();

        // Get current files set
        let mut current_paths = std::collections::HashSet::new();

        for f in &files {
            let rel = f.strip_prefix(root).unwrap_or(f);
            let rel_str = rel.to_string_lossy().replace('\\', "/");
            current_paths.insert(rel_str.clone());

            let needs_update = match self.check_stale(&conn, f, &rel_str) {
                Ok(needs) => needs,
                Err(_) => true,
            };

            if needs_update {
                // Delete old entries
                conn.execute("DELETE FROM files WHERE path = ?1", [&rel_str])?;
                conn.execute("DELETE FROM symbols WHERE path = ?1", [&rel_str])?;
                conn.execute("DELETE FROM chunks WHERE path = ?1", [&rel_str])?;

                if let Err(e) = self.index_file(&conn, root, f) {
                    tracing_err(&e, f);
                }
            }
        }

        // Delete files that no longer exist
        let db_paths: Vec<String> = {
            let mut stmt = conn.prepare("SELECT path FROM files")?;
            let rows = stmt.query_map([], |row| row.get(0))?;
            rows.filter_map(|r| r.ok()).collect()
        };

        for db_path in db_paths {
            if !current_paths.contains(&db_path) {
                conn.execute("DELETE FROM files WHERE path = ?1", [&db_path])?;
                conn.execute("DELETE FROM symbols WHERE path = ?1", [&db_path])?;
                conn.execute("DELETE FROM chunks WHERE path = ?1", [&db_path])?;
            }
        }

        conn.execute(
            "INSERT INTO chunks_fts(chunks_fts) VALUES('rebuild')",
            [],
        )?;

        Self::store_meta(&conn, "last_updated", &now)?;

        Ok(())
    }

    fn check_stale(&self, conn: &Connection, path: &Path, rel_str: &str) -> Result<bool> {
        let meta = match std::fs::metadata(path) {
            Ok(m) => m,
            Err(_) => return Ok(true),
        };
        let current_size = meta.len() as i64;
        let current_mtime = file_mtime(&meta);

        let db_size: Option<i64> = conn.query_row(
            "SELECT size FROM files WHERE path = ?1",
            [rel_str],
            |row| row.get(0),
        ).ok();

        let db_mtime: Option<i64> = conn.query_row(
            "SELECT mtime FROM files WHERE path = ?1",
            [rel_str],
            |row| row.get(0),
        ).ok();

        // Quick check: if mtime+size match, file likely unchanged
        match (&db_size, &db_mtime) {
            (Some(s), Some(t)) if *s == current_size && *t == current_mtime => return Ok(false),
            _ => {}
        }

        // Size or mtime changed — verify with content hash
        let db_hash: Option<String> = conn.query_row(
            "SELECT hash FROM files WHERE path = ?1",
            [rel_str],
            |row| row.get(0),
        ).ok().flatten();

        if let Some(ref old_hash) = db_hash {
            let content = match std::fs::read_to_string(path) {
                Ok(c) => c,
                Err(_) => return Ok(true),
            };
            let new_hash = compute_hash(&content);
            Ok(old_hash != &new_hash)
        } else {
            Ok(true)
        }
    }

    pub fn status(&self) -> Result<IndexStatus> {
        let conn = self.open()?;

        let file_count: usize = conn
            .query_row("SELECT COUNT(*) FROM files", [], |row| row.get(0))
            .unwrap_or(0);

        let chunk_count: usize = conn
            .query_row("SELECT COUNT(*) FROM chunks", [], |row| row.get(0))
            .unwrap_or(0);

        let symbol_count: usize = conn
            .query_row("SELECT COUNT(*) FROM symbols", [], |row| row.get(0))
            .unwrap_or(0);

        let last_updated: Option<String> = conn
            .query_row(
                "SELECT value FROM _meta WHERE key = 'last_updated'",
                [],
                |row| row.get(0),
            )
            .ok();

        let built = file_count > 0;

        let stale_count: usize = if built {
            0 // Approximate — real calculation would need fs walk
        } else {
            0
        };

        Ok(IndexStatus {
            built,
            file_count,
            chunk_count,
            symbol_count,
            last_updated,
            stale_count,
        })
    }

    pub fn search(
        &self,
        query: &str,
        top: usize,
    ) -> Result<Vec<crate::index::search::SearchResult>> {
        let conn = self.open()?;

        // FTS5 query with snippet
        let fts_query = query
            .split_whitespace()
            .map(|t| format!("\"{}\"", t.replace('"', "")))
            .collect::<Vec<_>>()
            .join(" OR ");

        let mut stmt = conn.prepare(
            "SELECT c.path, c.line_start, c.line_end, c.symbol_name, c.token_estimate,
                    snippet(chunks_fts, 2, '<b>', '</b>', '...', 40) as snippet,
                    rank
             FROM chunks c
             JOIN chunks_fts fts ON c.id = fts.rowid
             WHERE chunks_fts MATCH ?1
             ORDER BY rank
             LIMIT ?2",
        )?;

        let results = stmt.query_map(rusqlite::params![fts_query, top as i64], |row| {
            Ok(crate::index::search::SearchResult {
                path: row.get(0)?,
                line_start: row.get::<_, i64>(1)? as usize,
                line_end: row.get::<_, i64>(2)? as usize,
                symbol_name: row.get(3)?,
                token_estimate: row.get::<_, i64>(4)? as usize,
                score: row.get::<_, f64>(6)?,
                snippet: row.get::<_, String>(5)?,
            })
        })?;

        let mut out = Vec::new();
        for r in results {
            if let Ok(result) = r {
                out.push(result);
            }
        }

        // Fallback: if FTS returns nothing, try LIKE search
        if out.is_empty() && !query.is_empty() {
            let like_pattern = format!("%{}%", query);
            let mut stmt = conn.prepare(
                "SELECT path, line_start, line_end, symbol_name, token_estimate, content
                 FROM chunks
                 WHERE content LIKE ?1
                 LIMIT ?2",
            )?;
            let results = stmt.query_map(rusqlite::params![like_pattern, top as i64], |row| {
                let content: String = row.get(5)?;
                let snippet = if content.len() > 200 {
                    format!("{}...", &content[..200])
                } else {
                    content
                };
                Ok(crate::index::search::SearchResult {
                    path: row.get(0)?,
                    line_start: row.get::<_, i64>(1)? as usize,
                    line_end: row.get::<_, i64>(2)? as usize,
                    symbol_name: row.get(3)?,
                    score: 1.0,
                    token_estimate: row.get::<_, i64>(4)? as usize,
                    snippet,
                })
            })?;
            for r in results {
                if let Ok(result) = r {
                    out.push(result);
                }
            }
        }

        for result in &mut out {
            result.score = rerank_score(result);
        }
        out.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.path.cmp(&b.path))
                .then(a.line_start.cmp(&b.line_start))
        });
        if out.len() > top {
            out.truncate(top);
        }

        Ok(out)
    }

    pub fn add_finding(&self, category: &str, path: Option<&str>, content: &str) -> Result<FindingRecord> {
        let conn = self.open()?;
        schema::create_tables(&conn)?;
        let created_at = chrono_now();
        conn.execute(
            "INSERT INTO findings (category, path, content, created_at) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![category, path, content, created_at],
        )?;
        let id = conn.last_insert_rowid();
        Ok(FindingRecord {
            id,
            category: category.to_string(),
            path: path.map(ToOwned::to_owned),
            content: content.to_string(),
            created_at,
        })
    }

    pub fn recall_findings(&self, query: &str, limit: usize) -> Result<Vec<FindingRecord>> {
        let conn = self.open()?;
        schema::create_tables(&conn)?;
        let like = format!("%{}%", query);
        let mut stmt = conn.prepare(
            "SELECT id, category, path, content, created_at
             FROM findings
             WHERE category LIKE ?1 OR content LIKE ?1 OR COALESCE(path, '') LIKE ?1
             ORDER BY created_at DESC, id DESC
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(rusqlite::params![like, limit as i64], |row| {
            Ok(FindingRecord {
                id: row.get(0)?,
                category: row.get(1)?,
                path: row.get(2)?,
                content: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?;

        let mut out = Vec::new();
        for row in rows {
            if let Ok(record) = row {
                out.push(record);
            }
        }
        Ok(out)
    }

    pub fn recent_findings(&self, limit: usize) -> Result<Vec<FindingRecord>> {
        let conn = self.open()?;
        schema::create_tables(&conn)?;
        let mut stmt = conn.prepare(
            "SELECT id, category, path, content, created_at
             FROM findings
             ORDER BY created_at DESC, id DESC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(rusqlite::params![limit as i64], |row| {
            Ok(FindingRecord {
                id: row.get(0)?,
                category: row.get(1)?,
                path: row.get(2)?,
                content: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?;

        let mut out = Vec::new();
        for row in rows {
            if let Ok(record) = row {
                out.push(record);
            }
        }
        Ok(out)
    }

    fn store_meta(conn: &Connection, key: &str, value: &str) -> Result<()> {
        conn.execute(
            "CREATE TABLE IF NOT EXISTS _meta (key TEXT PRIMARY KEY, value TEXT NOT NULL)",
            [],
        )?;
        conn.execute(
            "INSERT OR REPLACE INTO _meta (key, value) VALUES (?1, ?2)",
            rusqlite::params![key, value],
        )?;
        Ok(())
    }
}

fn file_mtime(meta: &std::fs::Metadata) -> i64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn chrono_now() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| {
            let secs = d.as_secs();
            // Simple ISO-like format
            let days_since_epoch = secs / 86400;
            let time_of_day = secs % 86400;
            let hours = time_of_day / 3600;
            let minutes = (time_of_day % 3600) / 60;
            let seconds = time_of_day % 60;
            // Approximate date from Unix epoch
            let (year, month, day) = days_to_date(days_since_epoch as i64);
            format!(
                "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
                year, month, day, hours, minutes, seconds
            )
        })
        .unwrap_or_default()
}

fn days_to_date(days: i64) -> (i64, u32, u32) {
    // Algorithm from http://howardhinnant.github.io/date_algorithms.html
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u32;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}

fn detect_language(path: &Path) -> Option<String> {
    let kind = classify(path);
    match kind {
        FileKind::Rust => Some("Rust".to_string()),
        FileKind::Cpp => Some("C++".to_string()),
        _ => None,
    }
}

#[derive(Debug)]
pub struct ChunkRecord {
    pub path: String,
    pub line_start: usize,
    pub line_end: usize,
    pub symbol_name: Option<String>,
    pub token_estimate: usize,
    pub content: String,
}

pub fn chunk_file(
    path: &str,
    content: &str,
    symbols: &[crate::commands::symbols::RawSymbol],
) -> Vec<ChunkRecord> {
    let lines: Vec<&str> = content.lines().collect();
    let total_lines = lines.len();
    if total_lines == 0 {
        return vec![];
    }

    let mut chunks = Vec::new();
    let mut cursor = 0usize;

    // Build symbol line map: line -> symbol
    let line_symbols: std::collections::BTreeMap<usize, &crate::commands::symbols::RawSymbol> =
        symbols.iter().fold(std::collections::BTreeMap::new(), |mut acc, sym| {
            let line = sym.line.max(1);
            acc.entry(line - 1).or_insert(sym);
            acc
        });

    let symbol_lines: Vec<usize> = line_symbols.keys().copied().collect();

    if symbol_lines.is_empty() {
        // No symbols: chunk by fixed size 80-160 lines
        let chunk_size = 120;
        while cursor < total_lines {
            let end = (cursor + chunk_size).min(total_lines);
            let chunk_content = lines[cursor..end].join("\n");
            chunks.push(ChunkRecord {
                path: path.to_string(),
                line_start: cursor + 1,
                line_end: end,
                symbol_name: None,
                token_estimate: chunk_content.len() / 4,
                content: chunk_content,
            });
            cursor = end;
        }
    } else {
        // With symbols: chunk around function boundaries
        for i in 0..symbol_lines.len() {
            let _sym_line = symbol_lines[i];
            let sym_end = if i + 1 < symbol_lines.len() {
                symbol_lines[i + 1]
            } else {
                total_lines
            };

            let chunk_start = if i == 0 { 0 } else { symbol_lines[i - 1].max(0) };

            let start = chunk_start;
            let end = sym_end.min(total_lines);

            let section_lines = end - start;
            if section_lines > 200 {
                let mid = start + section_lines / 2;
                let c1 = lines[start..mid].join("\n");
                let s1 = line_symbols.get(&symbol_lines[i]).map(|s| s.name.clone());
                chunks.push(ChunkRecord {
                    path: path.to_string(),
                    line_start: start + 1,
                    line_end: mid,
                    symbol_name: s1,
                    token_estimate: c1.len() / 4,
                    content: c1,
                });
                let c2 = lines[mid..end].join("\n");
                let s2 = line_symbols.get(&symbol_lines[i]).map(|s| s.name.clone());
                chunks.push(ChunkRecord {
                    path: path.to_string(),
                    line_start: mid + 1,
                    line_end: end,
                    symbol_name: s2,
                    token_estimate: c2.len() / 4,
                    content: c2,
                });
            } else {
                let chunk_content = lines[start..end].join("\n");
                let sym_name = line_symbols.get(&symbol_lines[i]).map(|s| s.name.clone());
                chunks.push(ChunkRecord {
                    path: path.to_string(),
                    line_start: start + 1,
                    line_end: end,
                    symbol_name: sym_name,
                    token_estimate: chunk_content.len() / 4,
                    content: chunk_content,
                });
            }

            cursor = end;
        }

        // Handle any trailing content after last symbol
        if cursor < total_lines {
            while cursor < total_lines {
                let end = (cursor + 120).min(total_lines);
                let chunk_content = lines[cursor..end].join("\n");
                chunks.push(ChunkRecord {
                    path: path.to_string(),
                    line_start: cursor + 1,
                    line_end: end,
                    symbol_name: None,
                    token_estimate: chunk_content.len() / 4,
                    content: chunk_content,
                });
                cursor = end;
            }
        }
    }

    chunks
}

fn compute_hash(content: &str) -> String {
    let mut hasher = DefaultHasher::new();
    content.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

fn tracing_err(err: &anyhow::Error, path: &Path) {
    eprintln!(
        "Warning: could not index {}: {}",
        path.display(),
        err
    );
}

fn rerank_score(result: &crate::index::search::SearchResult) -> f64 {
    let path = Path::new(&result.path);
    let kind = classify(path);
    let mut score = -result.score;

    if result.path.starts_with("src/") {
        score += 30.0;
    }
    if result.path.ends_with(".rs") {
        score += 18.0;
    }
    if result.path.starts_with("tests/") {
        score -= 6.0;
    }
    if matches!(kind, FileKind::Docs) {
        score -= 20.0;
    }
    if matches!(kind, FileKind::Build) {
        score -= 8.0;
    }
    if result.path.starts_with("target/") || result.path.starts_with(".mb/") {
        score -= 30.0;
    }
    if result.token_estimate > 500 {
        score -= 12.0;
    } else if result.token_estimate > 250 {
        score -= 6.0;
    }
    if result.symbol_name.is_some() {
        score += 4.0;
    }

    score
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rerank_prefers_rust_source_over_docs() {
        let rust_result = crate::index::search::SearchResult {
            path: "src/diagnostics/summary.rs".to_string(),
            line_start: 1,
            line_end: 10,
            symbol_name: Some("DiagnosticSummary".to_string()),
            score: -3.8,
            token_estimate: 32,
            snippet: "summary".to_string(),
        };
        let docs_result = crate::index::search::SearchResult {
            path: "update.md".to_string(),
            line_start: 300,
            line_end: 610,
            symbol_name: Some("allocate_time".to_string()),
            score: -6.1,
            token_estimate: 1371,
            snippet: "summary".to_string(),
        };

        assert!(rerank_score(&rust_result) > rerank_score(&docs_result));
    }
}
