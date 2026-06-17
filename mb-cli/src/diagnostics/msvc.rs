use regex::Regex;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct MsvcDiagnostic {
    pub level: String,
    pub code: String,
    pub message: String,
    pub path: String,
    pub line: usize,
    pub column: usize,
}

#[allow(dead_code)]
pub fn parse_msvc_line(line: &str) -> Option<MsvcDiagnostic> {
    // MSVC format: path(line,column): error Cxxxx: message
    //                path(line): warning Cxxxx: message
    let re = Regex::new(r"^([^:]+)\((\d+)(?:,(\d+))?\):\s+(error|warning)\s+(C\d+):\s+(.+)$").ok()?;
    if let Some(cap) = re.captures(line) {
        return Some(MsvcDiagnostic {
            path: cap[1].to_string(),
            line: cap[2].parse().ok()?,
            column: cap.get(3).and_then(|m| m.as_str().parse().ok()).unwrap_or(0),
            level: cap[4].to_string(),
            code: cap[5].to_string(),
            message: cap[6].to_string(),
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_msvc_error_line() {
        let line = "main3.cpp(15,5): error C2143: syntax error: missing ';' before '}'";
        let diag = parse_msvc_line(line).unwrap();
        assert_eq!(diag.path, "main3.cpp");
        assert_eq!(diag.line, 15);
        assert_eq!(diag.column, 5);
        assert_eq!(diag.level, "error");
        assert_eq!(diag.code, "C2143");
        assert_eq!(diag.message, "syntax error: missing ';' before '}'");
    }

    #[test]
    fn parse_msvc_warning_line() {
        let line = "main3.cpp(22): warning C4100: 'turn': unreferenced formal parameter";
        let diag = parse_msvc_line(line).unwrap();
        assert_eq!(diag.level, "warning");
        assert_eq!(diag.line, 22);
        assert_eq!(diag.message, "'turn': unreferenced formal parameter");
    }

    #[test]
    fn parse_msvc_non_diagnostic_returns_none() {
        assert!(parse_msvc_line("build succeeded").is_none());
    }
}
