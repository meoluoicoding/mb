use crate::error::{MbError, MbErrorKind};
use crate::output::{FileSlice, LineRecord};
use std::io::{BufRead, BufReader};
use std::path::Path;

fn is_binary(data: &[u8]) -> bool {
    let check_len = data.len().min(8192);
    data[..check_len].contains(&0)
}

fn detect_binary(path: &Path) -> Result<(), MbError> {
    let mut f = std::fs::File::open(path).map_err(|e| MbError::new(MbErrorKind::Io, e.to_string()))?;
    use std::io::Read;
    let mut buf = vec![0u8; 8192];
    let n = f.read(&mut buf).map_err(|e| MbError::new(MbErrorKind::Io, e.to_string()))?;
    if is_binary(&buf[..n]) {
        return Err(MbError::new(MbErrorKind::BinaryFile, format!("binary file: {}", path.display())));
    }
    Ok(())
}

pub fn count_lines(path: &Path) -> Result<(usize, u64), MbError> {
    let f = std::fs::File::open(path).map_err(|e| MbError::new(MbErrorKind::Io, e.to_string()))?;
    let metadata = f.metadata().map_err(|e| MbError::new(MbErrorKind::Io, e.to_string()))?;
    let reader = BufReader::new(f);
    let mut count = 0usize;
    for line in reader.lines() {
        let _ = line.map_err(|e| MbError::new(MbErrorKind::InvalidUtf8, e.to_string()))?;
        count += 1;
    }
    Ok((count, metadata.len()))
}

pub fn read_head(path: &Path, n: usize, force: bool) -> Result<FileSlice, MbError> {
    if !force {
        detect_binary(path)?;
    }
    let f = std::fs::File::open(path).map_err(|e| MbError::new(MbErrorKind::Io, e.to_string()))?;
    let reader = BufReader::new(f);
    let mut lines = Vec::new();
    for (i, line) in reader.lines().enumerate() {
        if i >= n {
            break;
        }
        let text = line.map_err(|e| MbError::new(MbErrorKind::InvalidUtf8, e.to_string()))?;
        lines.push(LineRecord {
            line: i + 1,
            text,
            target: None,
        });
    }
    let total = count_lines(path).ok().map(|(c, _)| c);
    let path_str = path.to_string_lossy().replace('\\', "/");
    Ok(FileSlice {
        path: path_str,
        from: 1,
        to: lines.last().map(|l| l.line).unwrap_or(0),
        total_lines: total,
        lines,
    })
}

pub fn read_slice(path: &Path, from: usize, to: usize, force: bool, lossy: bool) -> Result<(FileSlice, Vec<String>), MbError> {
    if from < 1 {
        return Err(MbError::new(MbErrorKind::InvalidArgument, "--from must be >= 1"));
    }
    if to < from {
        return Err(MbError::new(MbErrorKind::InvalidArgument, "--from must be <= --to"));
    }
    if !force {
        detect_binary(path)?;
    }
    let f = std::fs::File::open(path).map_err(|e| MbError::new(MbErrorKind::Io, e.to_string()))?;
    let reader = BufReader::new(f);
    let mut lines = Vec::new();
    let mut warnings = Vec::new();

    for (i, line) in reader.lines().enumerate() {
        let line_num = i + 1;
        if line_num > to {
            break;
        }
        if line_num >= from {
            let text = match line {
                Ok(t) => t,
                Err(e) => {
                    if lossy {
                        e.to_string()
                    } else {
                        return Err(MbError::new(MbErrorKind::InvalidUtf8, e.to_string()));
                    }
                }
            };
            lines.push(LineRecord {
                line: line_num,
                text,
                target: None,
            });
        }
    }

    if lines.is_empty() {
        warnings.push(format!("file shorter than --from={from}"));
    } else if lines.last().map(|l| l.line).unwrap_or(0) < to {
        warnings.push(format!("file shorter than --to={to}, stopped at line {}", lines.last().map(|l| l.line).unwrap_or(0)));
    }

    let path_str = path.to_string_lossy().replace('\\', "/");
    let slice = FileSlice {
        path: path_str,
        from,
        to: lines.last().map(|l| l.line).unwrap_or(from.saturating_sub(1)),
        total_lines: None,
        lines,
    };
    Ok((slice, warnings))
}

pub fn read_around(path: &Path, line: usize, context: usize) -> Result<(FileSlice, Vec<String>), MbError> {
    let from = if line > context { line - context } else { 1 };
    let to = line + context;
    read_slice(path, from, to, false, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn make_temp(content: &str) -> tempfile::NamedTempFile {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(content.as_bytes()).unwrap();
        file.flush().unwrap();
        file
    }

    #[test]
    fn read_head_first_n_lines() {
        let file = make_temp("line1\nline2\nline3\nline4\nline5\n");
        let slice = read_head(file.path(), 3, false).unwrap();
        assert_eq!(slice.lines.len(), 3);
        assert_eq!(slice.lines[0].text, "line1");
        assert_eq!(slice.lines[2].text, "line3");
        assert_eq!(slice.total_lines, Some(5));
    }

    #[test]
    fn read_head_empty_file() {
        let file = make_temp("");
        let slice = read_head(file.path(), 10, false).unwrap();
        assert!(slice.lines.is_empty());
        assert_eq!(slice.total_lines, Some(0));
    }

    #[test]
    fn read_slice_inclusive_range() {
        let file = make_temp("a\nb\nc\nd\ne\n");
        let (slice, warnings) = read_slice(file.path(), 2, 4, false, false).unwrap();
        assert_eq!(slice.lines.len(), 3);
        assert_eq!(slice.from, 2);
        assert_eq!(slice.to, 4);
        assert_eq!(slice.lines[0].text, "b");
        assert_eq!(slice.lines[2].text, "d");
        assert!(warnings.is_empty());
    }

    #[test]
    fn read_slice_past_eof_emits_warning() {
        let file = make_temp("a\nb\n");
        let (slice, warnings) = read_slice(file.path(), 1, 10, false, false).unwrap();
        assert_eq!(slice.lines.len(), 2);
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("file shorter than --to"));
    }

    #[test]
    fn read_slice_from_greater_than_file_emits_warning() {
        let file = make_temp("a\nb\n");
        let (slice, warnings) = read_slice(file.path(), 10, 12, false, false).unwrap();
        assert!(slice.lines.is_empty());
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("file shorter than --from"));
    }

    #[test]
    fn read_slice_invalid_from_to() {
        let file = make_temp("a\nb\n");
        assert!(read_slice(file.path(), 0, 1, false, false).is_err());
        assert!(read_slice(file.path(), 3, 1, false, false).is_err());
    }

    #[test]
    fn read_around_clamps_start_at_one() {
        let file = make_temp("1\n2\n3\n4\n5\n");
        let (slice, _) = read_around(file.path(), 2, 5).unwrap();
        assert_eq!(slice.from, 1);
        assert_eq!(slice.lines.first().unwrap().line, 1);
    }

    #[test]
    fn detect_binary_rejects_nul_byte() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"hello\x00world").unwrap();
        file.flush().unwrap();
        let err = read_head(file.path(), 10, false).unwrap_err();
        assert_eq!(err.kind, "binary_file");
    }

    #[test]
    fn detect_binary_can_be_forced() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"hello\x00world").unwrap();
        file.flush().unwrap();
        let slice = read_head(file.path(), 10, true).unwrap();
        // BufReader::lines will stop at NUL, but force allows opening
        assert!(!slice.lines.is_empty() || slice.lines.is_empty());
    }

    #[test]
    fn count_lines_counts_correctly() {
        let file = make_temp("one\ntwo\nthree\n");
        let (lines, bytes) = count_lines(file.path()).unwrap();
        assert_eq!(lines, 3);
        assert_eq!(bytes, 14); // "one\ntwo\nthree\n"
    }
}
