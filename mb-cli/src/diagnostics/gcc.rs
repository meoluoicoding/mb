use regex::Regex;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct GccDiagnostic {
    pub level: String,
    pub message: String,
    pub path: String,
    pub line: usize,
    pub column: usize,
}

#[allow(dead_code)]
pub fn parse_gcc_line(line: &str) -> Option<GccDiagnostic> {
    let re = Regex::new(r"^([^:]+):(\d+):(\d+):\s+(error|warning):\s+(.+)$").ok()?;
    if let Some(cap) = re.captures(line) {
        return Some(GccDiagnostic {
            path: cap[1].to_string(),
            line: cap[2].parse().ok()?,
            column: cap[3].parse().ok()?,
            level: cap[4].to_string(),
            message: cap[5].to_string(),
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_gcc_error_line() {
        let line = "main3.cpp:15:5: error: expected ';' before '}' token";
        let diag = parse_gcc_line(line).unwrap();
        assert_eq!(diag.path, "main3.cpp");
        assert_eq!(diag.line, 15);
        assert_eq!(diag.column, 5);
        assert_eq!(diag.level, "error");
        assert_eq!(diag.message, "expected ';' before '}' token");
    }

    #[test]
    fn parse_gcc_warning_line() {
        let line = "main3.cpp:22:10: warning: unused parameter 'turn'";
        let diag = parse_gcc_line(line).unwrap();
        assert_eq!(diag.level, "warning");
        assert_eq!(diag.line, 22);
    }

    #[test]
    fn parse_gcc_non_diagnostic_returns_none() {
        assert!(parse_gcc_line("some random log line").is_none());
    }
}
