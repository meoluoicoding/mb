use crate::grep::match_record::MatchRecord;
use regex::Regex;
use std::path::Path;

pub fn search_file(
    path: &Path,
    display_path: &str,
    re: &Regex,
    context: usize,
    max_matches: usize,
    files_with_matches: bool,
    count_only: bool,
    results: &mut Vec<MatchRecord>,
    current_matches: &mut usize,
) -> Result<(bool, usize), std::io::Error> {
    let content = std::fs::read_to_string(path)?;
    let lines: Vec<&str> = content.lines().collect();
    let mut match_count = 0;
    let path_str = display_path.to_string();

    for (i, line) in lines.iter().enumerate() {
        if *current_matches >= max_matches {
            return Ok((true, match_count));
        }

        if re.is_match(line) {
            match_count += 1;
            *current_matches += 1;

            if files_with_matches {
                results.push(MatchRecord {
                    path: path_str.clone(),
                    line: 0,
                    column: 0,
                    text: String::new(),
                    before: None,
                    after: None,
                });
                return Ok((false, 1));
            }

            if count_only {
                continue;
            }

            let m = re.find(line).expect("regex just matched");

            let before: Vec<String> = if context > 0 {
                let start = if i >= context { i - context } else { 0 };
                lines[start..i].iter().enumerate().map(|(j, l)| {
                    let line_num = start + j + 1;
                    format!("{line_num}|{l}")
                }).collect()
            } else {
                Vec::new()
            };

            let after: Vec<String> = if context > 0 {
                let end = (i + context + 1).min(lines.len());
                lines[i + 1..end].iter().enumerate().map(|(j, l)| {
                    let line_num = i + j + 2;
                    format!("{line_num}|{l}")
                }).collect()
            } else {
                Vec::new()
            };

            results.push(MatchRecord {
                path: path_str.clone(),
                line: i + 1,
                column: m.start() + 1,
                text: line.to_string(),
                before: Some(before),
                after: Some(after),
            });
        }
    }
    Ok((false, match_count))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn search_file_finds_matches() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"foo\nbar\nbaz\n").unwrap();
        file.flush().unwrap();

        let re = Regex::new("bar").unwrap();
        let mut results = Vec::new();
        let mut current = 0;
        let (truncated, count) = search_file(file.path(), "test.txt", &re, 1, 10, false, false, &mut results, &mut current).unwrap();

        assert!(!truncated);
        assert_eq!(count, 1);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].line, 2);
        assert_eq!(results[0].text, "bar");
        assert_eq!(results[0].before.as_ref().unwrap().len(), 1);
        assert_eq!(results[0].after.as_ref().unwrap().len(), 1);
    }

    #[test]
    fn search_file_respects_limit() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"foo\nfoo\nfoo\nfoo\n").unwrap();
        file.flush().unwrap();

        let re = Regex::new("foo").unwrap();
        let mut results = Vec::new();
        let mut current = 0;
        let (truncated, count) = search_file(file.path(), "test.txt", &re, 0, 2, false, false, &mut results, &mut current).unwrap();

        assert!(truncated);
        assert_eq!(count, 2);
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn search_file_files_with_matches() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"hello world\n").unwrap();
        file.flush().unwrap();

        let re = Regex::new("world").unwrap();
        let mut results = Vec::new();
        let mut current = 0;
        let (truncated, count) = search_file(file.path(), "test.txt", &re, 0, 10, true, false, &mut results, &mut current).unwrap();

        assert!(!truncated);
        assert_eq!(count, 1);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].path, "test.txt");
    }

    #[test]
    fn search_file_count_only() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"a\na\na\n").unwrap();
        file.flush().unwrap();

        let re = Regex::new("a").unwrap();
        let mut results = Vec::new();
        let mut current = 0;
        let (truncated, count) = search_file(file.path(), "test.txt", &re, 0, 10, false, true, &mut results, &mut current).unwrap();

        assert!(!truncated);
        assert_eq!(count, 3);
        assert!(results.is_empty());
    }
}
