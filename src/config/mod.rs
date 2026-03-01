use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Log mapping configuration for a specific format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogMapping {
    /// JSONPath for timestamp field
    #[serde(default)]
    pub timestamp: Option<String>,

    /// JSONPath or field name for level
    #[serde(default)]
    pub level: Option<String>,

    /// JSONPath or field name for message
    #[serde(default)]
    pub message: Option<String>,

    /// JSONPath or field name for service
    #[serde(default)]
    pub service: Option<String>,

    /// JSONPath or field name for trace ID
    #[serde(default)]
    pub trace_id: Option<String>,

    /// JSONPath or field name for span ID
    #[serde(default)]
    pub span_id: Option<String>,

    /// Regex pattern for text logs
    #[serde(default)]
    pub regex: Option<String>,

    // CSS selectors for HTML logs (removed)
    #[serde(default)]
    pub selectors: Option<HashMap<String, String>>,

    /// Additional custom fields to extract
    #[serde(default)]
    pub extra_fields: Option<HashMap<String, String>>,
}

impl LogMapping {
    pub fn new() -> Self {
        Self {
            timestamp: None,
            level: None,
            message: None,
            service: None,
            trace_id: None,
            span_id: None,
            regex: None,
            selectors: None,
            extra_fields: None,
        }
    }
}

impl Default for LogMapping {
    fn default() -> Self {
        Self::new()
    }
}

/// Main configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Log format mappings
    #[serde(default)]
    pub log_mappings: HashMap<String, LogMapping>,

    /// Display settings
    #[serde(default)]
    pub display: DisplayConfig,
}

/// Display configuration
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DisplayConfig {
    /// Number of events to display per page
    pub events_per_page: Option<usize>,

    /// Show timestamp
    pub show_timestamp: Option<bool>,

    /// Show service
    pub show_service: Option<bool>,

    /// Show trace ID
    pub show_trace_id: Option<bool>,

    /// Theme: "light" or "dark"
    pub theme: Option<String>,
}


impl Config {
    /// Create default configuration
    pub fn default_config() -> Self {
        let mut log_mappings = HashMap::new();

        // HTML mapping removed
        // Default HTML mapping
        log_mappings.insert(
            "html".to_string(),
            LogMapping {
                selectors: Some({
                    let mut m = HashMap::new();
                    m.insert("timestamp".to_string(), "div.timestamp".to_string());
                    m.insert("level".to_string(), "span.level".to_string());
                    m.insert("message".to_string(), "div.message".to_string());
                    m.insert("service".to_string(), "span.service".to_string());
                    m
                }),
                ..Default::default()
            },
        );

        // Default text mapping
        log_mappings.insert(
            "text".to_string(),
            LogMapping {
                regex: Some(
                    r"^(?P<timestamp>\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z?)\s+\[(?P<level>\w+)\]\s+(?P<service>[\w-]+):\s+(?P<message>.*)$".to_string()
                ),
                ..Default::default()
            },
        );

        Self {
            log_mappings,
            display: DisplayConfig {
                events_per_page: Some(100),
                show_timestamp: Some(true),
                show_service: Some(true),
                show_trace_id: Some(true),
                theme: Some("dark".to_string()),
            },
        }
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default_config();
        assert!(config.log_mappings.contains_key("jsonl"));
        // assert!(config.log_mappings.contains_key("html"));
        assert!(config.log_mappings.contains_key("text"));
    }
}
