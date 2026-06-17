use crate::error::MbError;
use serde::Serialize;

#[derive(Serialize)]
pub struct Envelope<T: Serialize> {
    pub ok: bool,
    pub command: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<MbError>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    pub truncated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_hint: Option<CostHint>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub freshness: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<Vec<String>>,
}

#[derive(Serialize)]
pub struct CostHint {
    pub estimated_tokens: usize,
    pub strategy: String,
}

impl<T: Serialize> Envelope<T> {
    pub fn success(command: &'static str, data: T) -> Self {
        Self {
            ok: true,
            command,
            data: Some(data),
            error: None,
            warnings: Vec::new(),
            truncated: false,
            cost_hint: None,
            freshness: None,
            source: None,
        }
    }

    pub fn with_warnings(mut self, warnings: Vec<String>) -> Self {
        self.warnings = warnings;
        self
    }

    pub fn truncated(mut self) -> Self {
        self.truncated = true;
        self
    }

    pub fn with_cost(mut self, estimated_tokens: usize, strategy: &str) -> Self {
        self.cost_hint = Some(CostHint {
            estimated_tokens,
            strategy: strategy.to_string(),
        });
        self
    }

    pub fn with_freshness(mut self, freshness: &str) -> Self {
        self.freshness = Some(freshness.to_string());
        self
    }

    pub fn with_source(mut self, source: Vec<String>) -> Self {
        self.source = Some(source);
        self
    }
}

pub fn print_json<T: Serialize>(envelope: &Envelope<T>) {
    println!(
        "{}",
        serde_json::to_string_pretty(envelope).unwrap_or_default()
    );
}

#[derive(Debug, Serialize, Clone)]
pub struct LineRecord {
    pub line: usize,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct FileSlice {
    pub path: String,
    pub from: usize,
    pub to: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_lines: Option<usize>,
    pub lines: Vec<LineRecord>,
}

pub fn print_header(path: &str, from: usize, to: usize) {
    println!("==> {path}:{from}-{to}");
}

pub fn print_lines(lines: &[LineRecord]) {
    for record in lines {
        if record.target == Some(true) {
            println!("> {:>4} | {}", record.line, record.text);
        } else {
            println!("  {:>4} | {}", record.line, record.text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_success() {
        let env: Envelope<i32> = Envelope::success("test", 42);
        assert!(env.ok);
        assert_eq!(env.command, "test");
        assert_eq!(env.data, Some(42));
        assert!(env.error.is_none());
        assert!(env.warnings.is_empty());
        assert!(!env.truncated);
    }

    #[test]
    fn envelope_with_warnings() {
        let env: Envelope<i32> = Envelope::success("test", 1).with_warnings(vec!["w1".to_string()]);
        assert_eq!(env.warnings.len(), 1);
    }

    #[test]
    fn envelope_truncated() {
        let env: Envelope<i32> = Envelope::success("test", 1).truncated();
        assert!(env.truncated);
    }

    #[test]
    fn line_record_serializes_without_target_when_none() {
        let record = LineRecord {
            line: 5,
            text: "hello".to_string(),
            target: None,
        };
        let json = serde_json::to_value(&record).unwrap();
        assert_eq!(json["line"], 5);
        assert!(json.get("target").is_none());
    }

    #[test]
    fn line_record_serializes_target_when_some() {
        let record = LineRecord {
            line: 5,
            text: "hello".to_string(),
            target: Some(true),
        };
        let json = serde_json::to_value(&record).unwrap();
        assert_eq!(json["target"], true);
    }
}
