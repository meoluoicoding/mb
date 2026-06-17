use crate::grep::match_record::MatchRecord;
use grep_regex::RegexMatcherBuilder;
use grep_searcher::{Searcher, SearcherBuilder, Sink, SinkMatch, SinkContext, SinkContextKind};
use std::path::Path;

pub struct GrepOptions {
    pub multiline: bool,
    pub invert_match: bool,
    pub replace: Option<String>,
    pub context: usize,
    pub before_context: Option<usize>,
    pub after_context: Option<usize>,
    pub files_with_matches: bool,
    pub count_only: bool,
    pub max_matches: usize,
}

impl Default for GrepOptions {
    fn default() -> Self {
        Self {
            multiline: false,
            invert_match: false,
            replace: None,
            context: 3,
            before_context: None,
            after_context: None,
            files_with_matches: false,
            count_only: false,
            max_matches: 1000,
        }
    }
}

pub fn build_matcher(
    pattern: &str,
    fixed_strings: bool,
    word_regexp: bool,
    multiline: bool,
    case_insensitive: bool,
) -> Result<grep_regex::RegexMatcher, anyhow::Error> {
    let mut builder = RegexMatcherBuilder::new();
    builder.case_insensitive(case_insensitive);

    let pattern_str = if fixed_strings {
        regex::escape(pattern)
    } else {
        pattern.to_string()
    };

    let pattern_str = if word_regexp {
        if fixed_strings {
            format!(r"(?-u:\b){}(?-u:\b)", pattern_str)
        } else {
            format!(r"\b{}\b", pattern_str)
        }
    } else {
        pattern_str
    };

    if multiline {
        builder.multi_line(true);
        builder.dot_matches_new_line(true);
    }

    Ok(builder.build(&pattern_str)?)
}

pub struct CollectingSink {
    pub results: Vec<MatchRecord>,
    display_path: String,
    current_matches: usize,
    max_matches: usize,
    files_with_matches: bool,
    count_only: bool,
    replace: Option<String>,
    match_count: usize,
    before_ctx: usize,
    after_ctx: usize,
    pending_before: Vec<(u64, String)>,
    pending_after_count: usize,
    current_match_line: Option<u64>,
}

impl CollectingSink {
    pub fn new(display_path: &str, opts: &GrepOptions) -> Self {
        Self {
            results: Vec::new(),
            display_path: display_path.to_string(),
            current_matches: 0,
            max_matches: opts.max_matches,
            files_with_matches: opts.files_with_matches,
            count_only: opts.count_only,
            replace: opts.replace.clone(),
            match_count: 0,
            before_ctx: opts.before_context.unwrap_or(opts.context),
            after_ctx: opts.after_context.unwrap_or(opts.context),
            pending_before: Vec::new(),
            pending_after_count: 0,
            current_match_line: None,
        }
    }
}

impl Sink for CollectingSink {
    type Error = std::io::Error;

    fn matched(
        &mut self,
        _searcher: &Searcher,
        mat: &SinkMatch<'_>,
    ) -> Result<bool, Self::Error> {
        self.match_count += 1;
        self.current_matches += 1;

        if self.files_with_matches {
            self.results.push(MatchRecord {
                path: self.display_path.clone(),
                line: 0,
                column: 0,
                text: String::new(),
                before: None,
                after: None,
                replacement: None,
            });
            return Ok(false);
        }

        if self.count_only {
            return Ok(self.current_matches < self.max_matches);
        }

        let line_bytes = mat.bytes();
        let line_str = String::from_utf8_lossy(line_bytes).trim_end_matches(|c| c == '\n' || c == '\r').to_string();
        let line_number = mat.line_number().unwrap_or(0) as usize;

        let column = 1usize;

        let display_text = if let Some(ref replacement) = self.replace {
            replacement.clone()
        } else {
            line_str.clone()
        };

        let before_lines: Vec<String> = if self.before_ctx > 0 {
            self.pending_before.iter().map(|(num, text)| format!("{num}|{text}")).collect()
        } else {
            Vec::new()
        };

        self.pending_before.clear();
        self.pending_after_count = self.after_ctx;
        self.current_match_line = Some(line_number as u64);

        self.results.push(MatchRecord {
            path: self.display_path.clone(),
            line: line_number,
            column,
            text: display_text,
            before: if before_lines.is_empty() { None } else { Some(before_lines) },
            after: None,
            replacement: self.replace.as_ref().map(|_| true),
        });

        Ok(self.current_matches < self.max_matches)
    }

    fn context(
        &mut self,
        _searcher: &Searcher,
        ctx: &SinkContext<'_>,
    ) -> Result<bool, Self::Error> {
        let line_bytes = ctx.bytes();
        let line_str = String::from_utf8_lossy(line_bytes).trim_end_matches(|c| c == '\n' || c == '\r').to_string();
        let line_num = ctx.line_number().unwrap_or(0);

        match ctx.kind() {
            SinkContextKind::Before => {
                if self.before_ctx > 0 {
                    self.pending_before.push((line_num, line_str));
                    if self.pending_before.len() > self.before_ctx {
                        self.pending_before.remove(0);
                    }
                }
            }
            SinkContextKind::After => {
                if self.pending_after_count > 0 {
                    self.pending_after_count -= 1;
                    if let Some(last) = self.results.last_mut() {
                        let after_line = format!("{line_num}|{line_str}");
                        match &mut last.after {
                            Some(ref mut after) => after.push(after_line),
                            None => last.after = Some(vec![after_line]),
                        }
                    }
                }
            }
            _ => {}
        }

        Ok(true)
    }

    fn context_break(&mut self, _searcher: &Searcher) -> Result<bool, Self::Error> {
        self.pending_before.clear();
        self.pending_after_count = 0;
        Ok(true)
    }
}

pub fn search_file(
    path: &Path,
    display_path: &str,
    matcher: &grep_regex::RegexMatcher,
    opts: &GrepOptions,
    results: &mut Vec<MatchRecord>,
    current_matches: &mut usize,
) -> Result<(bool, usize), std::io::Error> {
    let file = std::fs::File::open(path)?;

    let mut searcher = SearcherBuilder::new()
        .multi_line(opts.multiline)
        .before_context(opts.before_context.unwrap_or(opts.context))
        .after_context(opts.after_context.unwrap_or(opts.context))
        .invert_match(opts.invert_match)
        .line_number(true)
        .build();

    let mut sink = CollectingSink::new(display_path, opts);
    sink.current_matches = *current_matches;

    let _ = searcher.search_file(matcher, &file, &mut sink);

    *current_matches = sink.current_matches;
    let truncated = sink.current_matches >= opts.max_matches;
    let count = sink.match_count;

    results.append(&mut sink.results);

    Ok((truncated, count))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn test_matcher(pattern: &str) -> grep_regex::RegexMatcher {
        build_matcher(pattern, false, false, false, false).unwrap()
    }

    fn test_matcher_fixed(pattern: &str) -> grep_regex::RegexMatcher {
        build_matcher(pattern, true, false, false, false).unwrap()
    }

    fn test_matcher_word(pattern: &str) -> grep_regex::RegexMatcher {
        build_matcher(pattern, false, true, false, false).unwrap()
    }

    #[test]
    fn search_file_finds_matches() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"foo\nbar\nbaz\n").unwrap();
        file.flush().unwrap();

        let matcher = test_matcher("bar");
        let opts = GrepOptions::default();
        let mut results = Vec::new();
        let mut current = 0;
        let (truncated, count) =
            search_file(file.path(), "test.txt", &matcher, &opts, &mut results, &mut current).unwrap();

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

        let matcher = test_matcher("foo");
        let mut opts = GrepOptions::default();
        opts.max_matches = 2;
        opts.context = 0;
        let mut results = Vec::new();
        let mut current = 0;
        let (truncated, count) =
            search_file(file.path(), "test.txt", &matcher, &opts, &mut results, &mut current).unwrap();

        assert!(truncated);
        assert_eq!(count, 2);
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn search_file_files_with_matches() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"hello world\n").unwrap();
        file.flush().unwrap();

        let matcher = test_matcher("world");
        let mut opts = GrepOptions::default();
        opts.context = 0;
        opts.files_with_matches = true;
        let mut results = Vec::new();
        let mut current = 0;
        let (truncated, count) =
            search_file(file.path(), "test.txt", &matcher, &opts, &mut results, &mut current).unwrap();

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

        let matcher = test_matcher("a");
        let mut opts = GrepOptions::default();
        opts.count_only = true;
        opts.context = 0;
        let mut results = Vec::new();
        let mut current = 0;
        let (truncated, count) =
            search_file(file.path(), "test.txt", &matcher, &opts, &mut results, &mut current).unwrap();

        assert!(!truncated);
        assert_eq!(count, 3);
        assert!(results.is_empty());
    }

    #[test]
    fn search_file_invert_match() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"keep\nskip\nkeep\n").unwrap();
        file.flush().unwrap();

        let matcher = test_matcher("skip");
        let mut opts = GrepOptions::default();
        opts.invert_match = true;
        opts.context = 0;
        let mut results = Vec::new();
        let mut current = 0;
        let (truncated, count) =
            search_file(file.path(), "test.txt", &matcher, &opts, &mut results, &mut current).unwrap();

        assert!(!truncated);
        assert_eq!(count, 2);
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].text, "keep");
        assert_eq!(results[1].text, "keep");
    }

    #[test]
    fn search_file_fixed_strings() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"foo.bar\nfooXbar\nfoobar\n").unwrap();
        file.flush().unwrap();

        let matcher = test_matcher_fixed("foo.bar");
        let mut opts = GrepOptions::default();
        opts.context = 0;
        let mut results = Vec::new();
        let mut current = 0;
        search_file(file.path(), "test.txt", &matcher, &opts, &mut results, &mut current).unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].text, "foo.bar");
    }

    #[test]
    fn search_file_word_regexp() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"foo\nfoobar\nbar foo baz\n").unwrap();
        file.flush().unwrap();

        let matcher = test_matcher_word("foo");
        let mut opts = GrepOptions::default();
        opts.context = 0;
        let mut results = Vec::new();
        let mut current = 0;
        search_file(file.path(), "test.txt", &matcher, &opts, &mut results, &mut current).unwrap();

        assert_eq!(results.len(), 2);
        assert_eq!(results[0].text, "foo");
        assert_eq!(results[1].text, "bar foo baz");
    }

    #[test]
    fn search_file_replace() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"hello world\n").unwrap();
        file.flush().unwrap();

        let matcher = test_matcher("world");
        let mut opts = GrepOptions::default();
        opts.replace = Some("REPLACED".to_string());
        opts.context = 0;
        let mut results = Vec::new();
        let mut current = 0;
        search_file(file.path(), "test.txt", &matcher, &opts, &mut results, &mut current).unwrap();

        assert_eq!(results.len(), 1);
        assert!(results[0].replacement == Some(true));
    }

    #[test]
    fn build_matcher_case_insensitive() {
        let matcher = build_matcher("Foo", false, false, false, true).unwrap();
        let mut searcher = SearcherBuilder::new().line_number(true).build();
        let data = b"foo\nFOO\n";
        let mut sink = CollectingSink::new("test.txt", &GrepOptions {
            context: 0,
            ..GrepOptions::default()
        });
        let _ = searcher.search_slice(&matcher, data, &mut sink);
        assert_eq!(sink.match_count, 2);
    }

    #[test]
    fn build_matcher_fixed_strings_escapes() {
        let matcher = build_matcher("a.b(c)", true, false, false, false).unwrap();
        let mut searcher = SearcherBuilder::new().line_number(true).build();
        let data = b"a.b(c)\naxbxcx\n";
        let mut sink = CollectingSink::new("test.txt", &GrepOptions {
            context: 0,
            ..GrepOptions::default()
        });
        let _ = searcher.search_slice(&matcher, data, &mut sink);
        assert_eq!(sink.match_count, 1);
    }

    #[test]
    fn build_matcher_word_regexp() {
        let matcher = build_matcher("bar", false, true, false, false).unwrap();
        let mut searcher = SearcherBuilder::new().line_number(true).build();
        let data = b"foo bar baz\nfoobar\n";
        let mut sink = CollectingSink::new("test.txt", &GrepOptions {
            context: 0,
            ..GrepOptions::default()
        });
        let _ = searcher.search_slice(&matcher, data, &mut sink);
        assert_eq!(sink.match_count, 1);
    }

    #[test]
    fn search_file_before_after_context() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"a\nb\nc\nd\ne\n").unwrap();
        file.flush().unwrap();

        let matcher = test_matcher("c");
        let mut opts = GrepOptions::default();
        opts.before_context = Some(2);
        opts.after_context = Some(1);
        opts.context = 0;
        let mut results = Vec::new();
        let mut current = 0;
        search_file(file.path(), "test.txt", &matcher, &opts, &mut results, &mut current).unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].line, 3);
        assert_eq!(results[0].before.as_ref().unwrap().len(), 2);
        assert_eq!(results[0].after.as_ref().unwrap().len(), 1);
    }
}
