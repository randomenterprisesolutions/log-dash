use crate::engine::event::{Event, LogLevel};
use crate::engine::parser::{LogParser, ParserError, ParserResult};
use chrono::{DateTime, Utc};
use regex::Regex;
use serde_json::json;

/// Plain text log parser using regex patterns
#[derive(Debug, Clone)]
pub struct TextParser {}

impl TextParser {
    pub fn new() -> Self {
        Self {}
    }

    /// Get default regex patterns for common log formats
    fn get_default_patterns() -> Vec<(&'static str, &'static str)> {
        vec![
            // ISO 8601 format: 2024-03-01T10:00:00Z [INFO] service: message
            (
                r"^(?P<timestamp>\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z?)\s+\[(?P<level>\w+)\]\s+(?P<service>[\w-]+):\s+(?P<message>.*)$",
                "iso8601-bracket"
            ),
            // Syslog format: 2024-03-01 10:00:00 INFO service message
            (
                r"^(?P<timestamp>\d{4}-\d{2}-\d{2}\s+\d{2}:\d{2}:\d{2})\s+(?P<level>\w+)\s+(?P<service>[\w-]+)\s+(?P<message>.*)$",
                "syslog"
            ),
            // Simple format: INFO service message
            (
                r"^(?P<level>\w+)\s+(?P<service>[\w-]+)\s+(?P<message>.*)$",
                "simple"
            ),
        ]
    }

    /// Parse timestamp from common formats
    fn parse_timestamp(ts_str: &str) -> Option<DateTime<Utc>> {
        // Try ISO 8601
        if let Ok(dt) = DateTime::parse_from_rfc3339(ts_str) {
            return Some(dt.with_timezone(&Utc));
        }

        // Try with Z suffix
        let with_z = if ts_str.ends_with('Z') {
            ts_str.to_string()
        } else {
            format!("{}Z", ts_str)
        };

        if let Ok(dt) = DateTime::parse_from_rfc3339(&with_z) {
            return Some(dt.with_timezone(&Utc));
        }

        // Try basic format: YYYY-MM-DD HH:MM:SS
        if let Ok(dt) = DateTime::parse_from_rfc2822(&format!("{} +0000", ts_str)) {
            return Some(dt.with_timezone(&Utc));
        }

        None
    }
}

impl Default for TextParser {
    fn default() -> Self {
        Self::new()
    }
}

impl LogParser for TextParser {
    fn parse_line(&self, line: &str, _source_file: &str) -> ParserResult<Option<Event>> {
        let trimmed = line.trim();

        // Skip empty lines and comments
        if trimmed.is_empty() || trimmed.starts_with('#') {
            return Ok(None);
        }

        // Try each pattern
        for (pattern_str, _name) in Self::get_default_patterns() {
            if let Ok(pattern) = Regex::new(pattern_str) {
                if let Some(caps) = pattern.captures(trimmed) {
                    // Extract required fields
                    let timestamp_str = caps
                        .name("timestamp")
                        .map(|m| m.as_str())
                        .unwrap_or("2024-01-01T00:00:00Z");

                    let timestamp = Self::parse_timestamp(timestamp_str)
                        .ok_or_else(|| ParserError::ParseError("Invalid timestamp".to_string()))?;

                    let level_str = caps
                        .name("level")
                        .map(|m| m.as_str())
                        .unwrap_or("info");

                    let level = LogLevel::from_str(level_str).unwrap_or(LogLevel::Info);

                    let message = caps
                        .name("message")
                        .map(|m| m.as_str().to_string())
                        .unwrap_or_else(|| trimmed.to_string());

                    let service = caps
                        .name("service")
                        .map(|m| m.as_str().to_string())
                        .unwrap_or_else(|| "unknown".to_string());

                    let event = Event::builder()
                        .timestamp(timestamp)
                        .level(level)
                        .message(message)
                        .service(service)
                        .raw(json!({ "text": trimmed }))
                        .build()?;

                    return Ok(Some(event));
                }
            }
        }

        // If no pattern matches, create a basic event
        // Try to extract level from the beginning
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if !parts.is_empty() {
            let level_str = parts[0];
            let level = LogLevel::from_str(level_str).unwrap_or(LogLevel::Info);

            let event = Event::builder()
                .timestamp(Utc::now())
                .level(level)
                .message(trimmed.to_string())
                .service("unknown".to_string())
                .raw(json!({ "text": trimmed }))
                .build();

            return event.map(Some).map_err(|e| ParserError::ParseError(e));
        }

        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_iso8601_format() {
        let parser = TextParser::new();
        let line = "2024-03-01T10:00:00Z [INFO] api: test message";

        let event = parser
            .parse_line(line, "test.log")
            .unwrap()
            .expect("Should parse");

        assert_eq!(event.level, LogLevel::Info);
        assert_eq!(event.message, "test message");
        assert_eq!(event.service, "api");
    }

    #[test]
    fn test_parse_syslog_format() {
        let parser = TextParser::new();
        let line = "2024-03-01 10:00:00 ERROR api test message";

        let event = parser
            .parse_line(line, "test.log")
            .unwrap()
            .expect("Should parse");

        assert_eq!(event.level, LogLevel::Error);
        assert_eq!(event.message, "test message");
        assert_eq!(event.service, "api");
    }

    #[test]
    fn test_parse_simple_format() {
        let parser = TextParser::new();
        let line = "WARN service test message";

        let event = parser
            .parse_line(line, "test.log")
            .unwrap()
            .expect("Should parse");

        assert_eq!(event.level, LogLevel::Warn);
        assert_eq!(event.service, "service");
    }
}
