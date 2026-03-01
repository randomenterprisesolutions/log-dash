use chrono::{DateTime, Utc};
use serde_json::{json, Value};

/// Log level enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
    Fatal,
}

impl LogLevel {
    pub fn from_str(s: &str) -> Option<Self> {
        s.parse().ok()
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            LogLevel::Trace => "TRACE",
            LogLevel::Debug => "DEBUG",
            LogLevel::Info => "INFO",
            LogLevel::Warn => "WARN",
            LogLevel::Error => "ERROR",
            LogLevel::Fatal => "FATAL",
        }
    }
}

impl std::str::FromStr for LogLevel {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "trace" | "t" => Ok(LogLevel::Trace),
            "debug" | "d" => Ok(LogLevel::Debug),
            "info" | "i" => Ok(LogLevel::Info),
            "warn" | "warning" | "w" => Ok(LogLevel::Warn),
            "error" | "err" | "e" => Ok(LogLevel::Error),
            "fatal" | "f" | "critical" => Ok(LogLevel::Fatal),
            _ => Err(()),
        }
    }
}

impl std::fmt::Display for LogLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Core unified event type for all log formats
#[derive(Debug, Clone)]
pub struct Event {
    /// Unique event ID
    pub id: String,
    /// Timestamp of the event
    pub timestamp: DateTime<Utc>,
    /// Log level
    pub level: LogLevel,
    /// Main message
    pub message: String,
    /// Service that generated this log
    pub service: String,
    /// Trace ID for distributed tracing (OpenTelemetry)
    pub trace_id: Option<String>,
    /// Span ID for distributed tracing (OpenTelemetry)
    pub span_id: Option<String>,
    /// Raw JSON data (for complex queries)
    pub raw: Value,
}

impl Event {
    /// Create from builder
    pub fn builder() -> EventBuilder {
        EventBuilder::default()
    }
}

/// Builder for Event
#[derive(Default)]
pub struct EventBuilder {
    timestamp: Option<DateTime<Utc>>,
    level: Option<LogLevel>,
    message: Option<String>,
    service: Option<String>,
    trace_id: Option<String>,
    span_id: Option<String>,
    raw: Option<Value>,
}

impl EventBuilder {
    pub fn timestamp(mut self, timestamp: DateTime<Utc>) -> Self {
        self.timestamp = Some(timestamp);
        self
    }

    pub fn level(mut self, level: LogLevel) -> Self {
        self.level = Some(level);
        self
    }

    pub fn message(mut self, message: String) -> Self {
        self.message = Some(message);
        self
    }

    pub fn service(mut self, service: String) -> Self {
        self.service = Some(service);
        self
    }

    pub fn trace_id(mut self, trace_id: String) -> Self {
        self.trace_id = Some(trace_id);
        self
    }

    pub fn span_id(mut self, span_id: String) -> Self {
        self.span_id = Some(span_id);
        self
    }

    pub fn raw(mut self, raw: Value) -> Self {
        self.raw = Some(raw);
        self
    }

    pub fn build(self) -> Result<Event, String> {
        let timestamp = self.timestamp.ok_or("timestamp is required")?;
        let level = self.level.ok_or("level is required")?;
        let message = self.message.ok_or("message is required")?;
        let service = self.service.unwrap_or_else(|| "unknown".to_string());

        let id = uuid::Uuid::new_v4().to_string();

        Ok(Event {
            id,
            timestamp,
            level,
            message,
            service,
            trace_id: self.trace_id,
            span_id: self.span_id,
            raw: self.raw.unwrap_or_else(|| json!({})),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_level_from_str() {
        assert_eq!(LogLevel::from_str("info"), Some(LogLevel::Info));
        assert_eq!(LogLevel::from_str("ERROR"), Some(LogLevel::Error));
        assert_eq!(LogLevel::from_str("trace"), Some(LogLevel::Trace));
        assert_eq!(LogLevel::from_str("invalid"), None);
    }

    #[test]
    fn test_event_builder() {
        let event = Event::builder()
            .timestamp(Utc::now())
            .level(LogLevel::Info)
            .message("Test message".to_string())
            .service("test-service".to_string())
            .build()
            .unwrap();

        assert_eq!(event.level, LogLevel::Info);
        assert_eq!(event.message, "Test message");
        assert_eq!(event.service, "test-service");
    }
}
