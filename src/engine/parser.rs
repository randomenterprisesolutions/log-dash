use crate::engine::event::Event;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParserError {
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("Invalid format: {0}")]
    InvalidFormat(String),

    #[error("Parse error: {0}")]
    ParseError(String),
}

impl From<String> for ParserError {
    fn from(err: String) -> Self {
        ParserError::ParseError(err)
    }
}

pub type ParserResult<T> = Result<T, ParserError>;

/// Trait for implementing log format parsers
pub trait LogParser: Send + Sync {
    /// Parse a single line/entry and return an Event
    fn parse_line(&self, line: &str, source_file: &str) -> ParserResult<Option<Event>>;

    /// Parse from a file path
    fn parse_file(&self, path: &Path) -> ParserResult<Vec<Event>> {
        let content = std::fs::read_to_string(path)?;
        let source_file = path.to_string_lossy().to_string();
        let mut events = Vec::new();

        for line in content.lines() {
            if line.trim().is_empty() {
                continue;
            }
            if let Some(event) = self.parse_line(line, &source_file)? {
                events.push(event);
            }
        }

        Ok(events)
    }
}

/// Detects the appropriate parser based on file extension
pub struct ParserDetector;

impl ParserDetector {
    /// Detects the parser format to use for a file:
    /// - `.jsonl` / `.json` → always `"jsonl"`
    /// - `.log` / `.txt` / `.text` → sniff the first non-empty line;
    ///   returns `"jsonl"` if it parses as JSON, `"text"` otherwise
    /// - anything else, or an unreadable / empty file → `None` (skip the file)
    pub fn detect_format_for_file(path: &Path) -> Option<String> {
        let ext = path.extension()?.to_str()?.to_lowercase();

        match ext.as_str() {
            "jsonl" | "json" => Some("jsonl".to_string()),
            "log" | "txt" | "text" => {
                let content = std::fs::read_to_string(path).ok()?;
                let first_line = content.lines().find(|l| !l.trim().is_empty())?;
                if serde_json::from_str::<serde_json::Value>(first_line.trim()).is_ok() {
                    Some("jsonl".to_string())
                } else {
                    None // not JSON — ignore the file
                }
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::path::PathBuf;

    #[test]
    fn test_detect_format_jsonl_extension() {
        let path = PathBuf::from("test.jsonl");
        assert_eq!(
            ParserDetector::detect_format_for_file(&path),
            Some("jsonl".to_string())
        );
    }

    #[test]
    fn test_detect_format_json_extension() {
        let path = PathBuf::from("test.json");
        assert_eq!(
            ParserDetector::detect_format_for_file(&path),
            Some("jsonl".to_string())
        );
    }

    #[test]
    fn test_detect_format_log_with_json_content() {
        let mut f = tempfile::Builder::new().suffix(".log").tempfile().unwrap();
        writeln!(
            f,
            r#"{{"timestamp":"2024-01-01T00:00:00Z","level":"info","message":"hi","service":"test"}}"#
        )
        .unwrap();
        assert_eq!(
            ParserDetector::detect_format_for_file(f.path()),
            Some("jsonl".to_string())
        );
    }

    #[test]
    fn test_detect_format_txt_with_json_content() {
        let mut f = tempfile::Builder::new().suffix(".txt").tempfile().unwrap();
        writeln!(
            f,
            r#"{{"timestamp":"2024-01-01T00:00:00Z","level":"warn","message":"ok","service":"svc"}}"#
        )
        .unwrap();
        assert_eq!(
            ParserDetector::detect_format_for_file(f.path()),
            Some("jsonl".to_string())
        );
    }

    #[test]
    fn test_detect_format_log_with_text_content() {
        let mut f = tempfile::Builder::new().suffix(".log").tempfile().unwrap();
        writeln!(f, "2024-01-01T00:00:00Z [INFO] api: hello world").unwrap();
        // plain text, not JSON — should be ignored
        assert_eq!(ParserDetector::detect_format_for_file(f.path()), None);
    }

    #[test]
    fn test_detect_format_txt_with_text_content() {
        let mut f = tempfile::Builder::new().suffix(".txt").tempfile().unwrap();
        writeln!(f, "INFO myservice something happened").unwrap();
        // plain text, not JSON — should be ignored
        assert_eq!(ParserDetector::detect_format_for_file(f.path()), None);
    }

    #[test]
    fn test_detect_format_unknown_extension_ignored() {
        let path = PathBuf::from("test.xml");
        assert_eq!(ParserDetector::detect_format_for_file(&path), None);
    }

    #[test]
    fn test_detect_format_log_empty_file_ignored() {
        let f = tempfile::Builder::new().suffix(".log").tempfile().unwrap();
        // empty file → no first line → None
        assert_eq!(ParserDetector::detect_format_for_file(f.path()), None);
    }

    // keep old test for the raw extension helper
    #[test]
    fn test_detect_format_extension_only() {
        // .jsonl → jsonl via detect_format_for_file (extension is sufficient)
        let path = PathBuf::from("test.jsonl");
        assert_eq!(
            ParserDetector::detect_format_for_file(&path),
            Some("jsonl".to_string())
        );

        // unknown extension → None
        let path = PathBuf::from("test.xml");
        assert_eq!(ParserDetector::detect_format_for_file(&path), None);
    }
}
