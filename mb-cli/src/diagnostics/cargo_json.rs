use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct CargoDiagnostic {
    pub level: String,
    pub code: Option<String>,
    pub message: String,
    pub path: String,
    pub line: usize,
    pub column: usize,
    pub line_end: usize,
    pub column_end: usize,
    pub suggested_read: String,
}

#[allow(dead_code)]
pub fn parse_cargo_json_line(line: &str) -> Option<CargoDiagnostic> {
    let val: serde_json::Value = serde_json::from_str(line).ok()?;
    if val.get("reason")?.as_str()? != "compiler-message" {
        return None;
    }
    let msg = val.get("message")?;
    let level = msg.get("level")?.as_str()?.to_string();
    let message = msg.get("message")?.as_str()?.to_string();
    let code = msg.get("code").and_then(|c| c.get("code")).and_then(|c| c.as_str()).map(|c| c.to_string());

    let spans = msg.get("spans")?.as_array()?;
    for span in spans {
        let is_primary = span.get("is_primary").and_then(|p| p.as_bool()).unwrap_or(false);
        if !is_primary {
            continue;
        }
        let path = span.get("file_name")?.as_str()?.to_string();
        if path.is_empty() {
            continue;
        }
        let line = span.get("line_start")?.as_u64()? as usize;
        if line == 0 {
            continue;
        }
        let column = span.get("column_start")?.as_u64()? as usize;
        let line_end = span.get("line_end")?.as_u64()? as usize;
        let column_end = span.get("column_end")?.as_u64()? as usize;

        let suggested = format!("mb around {path} --line {line} --context 40");

        return Some(CargoDiagnostic {
            level,
            code,
            message,
            path,
            line,
            column,
            line_end,
            column_end,
            suggested_read: suggested,
        });
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_cargo_error() {
        let line = r#"{"reason":"compiler-message","message":{"level":"error","message":"cannot borrow","code":{"code":"E0502"},"spans":[{"file_name":"src/main.rs","line_start":10,"line_end":10,"column_start":13,"column_end":16,"is_primary":true}]}}"#;
        let diag = parse_cargo_json_line(line).unwrap();
        assert_eq!(diag.level, "error");
        assert_eq!(diag.code, Some("E0502".to_string()));
        assert_eq!(diag.path, "src/main.rs");
        assert_eq!(diag.line, 10);
        assert_eq!(diag.column, 13);
        assert_eq!(diag.line_end, 10);
        assert_eq!(diag.column_end, 16);
        assert_eq!(diag.suggested_read, "mb around src/main.rs --line 10 --context 40");
    }

    #[test]
    fn parse_cargo_warning() {
        let line = r#"{"reason":"compiler-message","message":{"level":"warning","message":"unused variable","code":{"code":"unused_variables"},"spans":[{"file_name":"src/lib.rs","line_start":5,"line_end":5,"column_start":9,"column_end":10,"is_primary":true}]}}"#;
        let diag = parse_cargo_json_line(line).unwrap();
        assert_eq!(diag.level, "warning");
        assert_eq!(diag.path, "src/lib.rs");
        assert_eq!(diag.line, 5);
    }

    #[test]
    fn parse_non_compiler_message_returns_none() {
        let line = r#"{"reason":"compiler-artifact","package_id":"foo"}"#;
        assert!(parse_cargo_json_line(line).is_none());
    }

    #[test]
    fn parse_invalid_json_returns_none() {
        assert!(parse_cargo_json_line("not json").is_none());
    }
}
