use crate::engine::event::{Event, LogLevel};
use chrono::{DateTime, Utc};
use regex::Regex;

/// Filter criteria for events
#[derive(Debug, Clone)]
pub struct FilterCriteria {
    pub levels: Option<Vec<LogLevel>>,
    /// Reserved for a future time-range filter UI control.
    pub time_range: Option<(DateTime<Utc>, DateTime<Utc>)>,
    pub message_regex: Option<Regex>,
    pub services: Option<Vec<String>>,
    pub trace_id: Option<String>,
    pub span_id: Option<String>,
    pub search_text: Option<String>,
}

impl FilterCriteria {
    pub fn new() -> Self {
        Self {
            levels: None,
            time_range: None,
            message_regex: None,
            services: None,
            trace_id: None,
            span_id: None,
            search_text: None,
        }
    }

    /// Builder for test helpers and future programmatic use.
    #[allow(dead_code)]
    pub fn with_levels(mut self, levels: Vec<LogLevel>) -> Self {
        self.levels = Some(levels);
        self
    }

    /// Builder for test helpers and future programmatic use.
    #[allow(dead_code)]
    pub fn with_message_regex(mut self, pattern: &str) -> Result<Self, regex::Error> {
        self.message_regex = Some(Regex::new(pattern)?);
        Ok(self)
    }

    /// Builder for test helpers and future programmatic use.
    #[allow(dead_code)]
    pub fn with_trace_id(mut self, trace_id: String) -> Self {
        self.trace_id = Some(trace_id);
        self
    }

    /// Apply filter to events
    pub fn apply(&self, events: &[Event]) -> Vec<Event> {
        events
            .iter()
            .filter(|e| self.matches(e))
            .cloned()
            .collect()
    }

    /// Check if an event matches all filter criteria
    pub fn matches(&self, event: &Event) -> bool {
        // Check level filter
        if let Some(ref levels) = self.levels {
            if !levels.contains(&event.level) {
                return false;
            }
        }

        // Check time range filter
        if let Some((start, end)) = self.time_range {
            if event.timestamp < start || event.timestamp > end {
                return false;
            }
        }

        // Check message regex filter
        if let Some(ref regex) = self.message_regex {
            if !regex.is_match(&event.message) {
                return false;
            }
        }

        // Check services filter
        if let Some(ref services) = self.services {
            if !services.contains(&event.service) {
                return false;
            }
        }

        // Check trace ID filter
        if let Some(ref trace_id) = self.trace_id {
            if event.trace_id.as_ref() != Some(trace_id) {
                return false;
            }
        }

        // Check span ID filter
        if let Some(ref span_id) = self.span_id {
            if event.span_id.as_ref() != Some(span_id) {
                return false;
            }
        }

        // Check search text filter (case-insensitive substring search on message, service, and raw JSON)
        if let Some(ref search) = self.search_text {
            let search_lower = search.to_lowercase();
            let message_match = event.message.to_lowercase().contains(&search_lower);
            let service_match = event.service.to_lowercase().contains(&search_lower);
            let json_match = event.raw.to_string().to_lowercase().contains(&search_lower);
            
            if !message_match && !service_match && !json_match {
                return false;
            }
        }

        true
    }
}

impl Default for FilterCriteria {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_by_level() {
        let event1 = Event::builder()
            .timestamp(Utc::now())
            .level(LogLevel::Info)
            .message("test".to_string())
            .service("service".to_string())
            .build()
            .unwrap();

        let event2 = Event::builder()
            .timestamp(Utc::now())
            .level(LogLevel::Error)
            .message("error".to_string())
            .service("service".to_string())
            .build()
            .unwrap();

        let filter = FilterCriteria::new().with_levels(vec![LogLevel::Error]);
        let events = vec![event1, event2];
        let filtered = filter.apply(&events);

        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].level, LogLevel::Error);
    }

    #[test]
    fn test_filter_by_message_regex() {
        let event1 = Event::builder()
            .timestamp(Utc::now())
            .level(LogLevel::Info)
            .message("database error".to_string())
            .service("service".to_string())
            .build()
            .unwrap();

        let event2 = Event::builder()
            .timestamp(Utc::now())
            .level(LogLevel::Info)
            .message("network timeout".to_string())
            .service("service".to_string())
            .build()
            .unwrap();

        let filter = FilterCriteria::new()
            .with_message_regex("database.*")
            .unwrap();
        let events = vec![event1, event2];
        let filtered = filter.apply(&events);

        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].message, "database error");
    }

    #[test]
    fn test_filter_by_trace_id() {
        let event1 = Event::builder()
            .timestamp(Utc::now())
            .level(LogLevel::Info)
            .message("test".to_string())
            .service("service".to_string())
            .trace_id("trace-123".to_string())
            .build()
            .unwrap();

        let event2 = Event::builder()
            .timestamp(Utc::now())
            .level(LogLevel::Info)
            .message("test".to_string())
            .service("service".to_string())
            .trace_id("trace-456".to_string())
            .build()
            .unwrap();

        let filter = FilterCriteria::new().with_trace_id("trace-123".to_string());
        let events = vec![event1, event2];
        let filtered = filter.apply(&events);

        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].trace_id.as_deref(), Some("trace-123"));
    }
}
