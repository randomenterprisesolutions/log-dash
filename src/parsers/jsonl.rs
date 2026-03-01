use crate::engine::event::{Event, LogLevel};
use crate::engine::parser::{LogParser, ParserError, ParserResult};
use chrono::{DateTime, Utc};
use serde_json::Value;

/// JSONL format parser (JSON Lines)
/// Handles OpenTelemetry and structured logging formats
pub struct JsonlParser;

impl JsonlParser {
    /// Try to extract a value using JSONPath-like syntax or direct key access
    fn extract_field(obj: &Value, path: &str) -> Option<Value> {
        // Simple JSONPath implementation for common patterns
        if path.starts_with("$.") {
            let keys: Vec<&str> = path[2..].split('.').collect();
            let mut current = obj;

            for key in keys {
                if let Some(next) = current.get(key) {
                    current = next;
                } else {
                    return None;
                }
            }
            Some(current.clone())
        } else {
            // Direct key
            obj.get(path).cloned()
        }
    }

    /// Convert JSON value to string
    fn value_to_string(value: &Value) -> String {
        match value {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Null => "null".to_string(),
            other => other.to_string(),
        }
    }

    /// Extract timestamp from common field names
    fn extract_timestamp(obj: &Value) -> Option<DateTime<Utc>> {
        let timestamp_fields = ["timestamp", "ts", "time", "datetime", "@timestamp"];

        for field in &timestamp_fields {
            if let Some(Value::String(ts_str)) = obj.get(*field) {
                // Try parsing common timestamp formats
                if let Ok(dt) = DateTime::parse_from_rfc3339(ts_str) {
                    return Some(dt.with_timezone(&Utc));
                }
                if let Ok(dt) = DateTime::parse_from_rfc2822(ts_str) {
                    return Some(dt.with_timezone(&Utc));
                }
                // Try parsing ISO format
                if let Ok(dt) = ts_str.parse::<DateTime<Utc>>() {
                    return Some(dt);
                }
            }
        }

        None
    }

    /// Extract log level from common field names
    fn extract_level(obj: &Value) -> LogLevel {
        let level_fields = ["level", "severity", "lvl", "msg_type"];

        for field in &level_fields {
            if let Some(value) = obj.get(*field) {
                let level_str = match value {
                    Value::String(s) => s.clone(),
                    other => Self::value_to_string(other),
                };

                if let Some(level) = LogLevel::from_str(&level_str) {
                    return level;
                }
            }
        }

        LogLevel::Info // default
    }

    /// Extract message from common field names, returning None when absent.
    fn extract_message(obj: &Value) -> Option<String> {
        let message_fields = ["message", "msg", "text", "log"];

        for field in &message_fields {
            if let Some(value) = obj.get(*field) {
                return Some(Self::value_to_string(value));
            }
        }

        None
    }

    /// Extract service from common field names, returning None when absent.
    fn extract_service(obj: &Value) -> Option<String> {
        let service_fields = ["service", "service_name", "app", "application", "host"];

        for field in &service_fields {
            if let Some(value) = obj.get(*field) {
                return Some(Self::value_to_string(value));
            }
        }

        None
    }
}

impl LogParser for JsonlParser {
    fn parse_line(&self, line: &str, source_file: &str) -> ParserResult<Option<Event>> {
        let trimmed = line.trim();

        // Skip empty lines
        if trimmed.is_empty() {
            return Ok(None);
        }

        // Parse JSON
        let json: Value = serde_json::from_str(trimmed)?;

        // Ensure it's an object
        if !json.is_object() {
            return Err(ParserError::InvalidFormat(
                "JSONL entries must be objects".to_string(),
            ));
        }

        // Extract required fields
        let timestamp = Self::extract_timestamp(&json)
            .ok_or_else(|| ParserError::ParseError("No valid timestamp found".to_string()))?;

        let level = Self::extract_level(&json);
        let message = Self::extract_message(&json).unwrap_or_default();
        let service = Self::extract_service(&json).unwrap_or_else(|| {
            // Fall back to the parent directory name of the source file
            std::path::Path::new(source_file)
                .parent()
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .unwrap_or("unknown")
                .to_string()
        });

        // Extract trace IDs
        let trace_id = Self::extract_field(&json, "$.traceId")
            .or_else(|| Self::extract_field(&json, "$.trace_id"))
            .map(|v| Self::value_to_string(&v));

        let span_id = Self::extract_field(&json, "$.spanId")
            .or_else(|| Self::extract_field(&json, "$.span_id"))
            .map(|v| Self::value_to_string(&v));

        let mut event = Event::builder()
            .timestamp(timestamp)
            .level(level)
            .message(message)
            .service(service)
            .raw(json.clone());

        if let Some(tid) = trace_id {
            event = event.trace_id(tid);
        }
        if let Some(sid) = span_id {
            event = event.span_id(sid);
        }

        Ok(Some(event.build()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_parse_jsonl_line() {
        let parser = JsonlParser;
        let line = r#"{"timestamp":"2024-03-01T10:00:00Z","level":"info","message":"test message","service":"api","traceId":"123"}"#;

        let event = parser
            .parse_line(line, "test.jsonl")
            .unwrap()
            .expect("Should parse");

        assert_eq!(event.level, LogLevel::Info);
        assert_eq!(event.message, "test message");
        assert_eq!(event.service, "api");
        assert_eq!(event.trace_id.as_deref(), Some("123"));
    }

    #[test]
    fn test_service_falls_back_to_parent_folder() {
        let parser = JsonlParser;
        // No "service" field in the JSON — should fall back to the parent folder name
        let line = r#"{"timestamp":"2024-03-01T10:00:00Z","level":"info","msg":"started","hostname":"host-001"}"#;

        let event = parser
            .parse_line(line, "/logs/api-gateway/logs.txt")
            .unwrap()
            .expect("Should parse");

        assert_eq!(event.service, "api-gateway");
    }

    #[test]
    fn test_service_explicit_field_takes_priority_over_folder() {
        let parser = JsonlParser;
        // Has "service" field — folder name must NOT override it
        let line = r#"{"timestamp":"2024-03-01T10:00:00Z","level":"info","message":"ok","service":"payment-service"}"#;

        let event = parser
            .parse_line(line, "/logs/some-folder/logs.txt")
            .unwrap()
            .expect("Should parse");

        assert_eq!(event.service, "payment-service");
    }

    #[test]
    fn test_extract_field() {
        let json = json!({
            "outer": {
                "inner": "value"
            }
        });

        assert_eq!(
            JsonlParser::extract_field(&json, "$.outer.inner"),
            Some(json!("value"))
        );
    }
}
