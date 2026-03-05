pub mod event;
pub mod parser;
pub mod filters;

pub use event::{Event, LogLevel};
pub use parser::ParserDetector;

use std::collections::BTreeSet;

/// Main engine that processes events
pub struct LogEngine {
    events: Vec<Event>,
    /// Incrementally maintained set of known service names (kept sorted by BTreeSet).
    services: BTreeSet<String>,
}

impl LogEngine {
    pub fn new() -> Self {
        Self {
            events: Vec::new(),
            services: BTreeSet::new(),
        }
    }

    /// Reset the engine to its initial empty state.
    pub fn clear(&mut self) {
        self.events.clear();
        self.services.clear();
    }

    /// Add events, updating the service registry incrementally.
    /// Sorts the incoming batch then merges it into the already-sorted master list
    /// in O(k log k + n) instead of O((n+k) log(n+k)).
    pub fn add_events(&mut self, new_events: Vec<Event>) {
        for event in &new_events {
            self.services.insert(event.service.clone());
        }

        let mut sorted_new = new_events;
        sorted_new.sort_by_key(|e| e.timestamp);

        let old = std::mem::take(&mut self.events);
        let mut merged = Vec::with_capacity(old.len() + sorted_new.len());
        let mut existing = old.into_iter().peekable();
        let mut incoming = sorted_new.into_iter().peekable();
        loop {
            match (
                existing.peek().map(|e| e.timestamp),
                incoming.peek().map(|e| e.timestamp),
            ) {
                (Some(ta), Some(tb)) => {
                    if ta <= tb {
                        merged.push(existing.next().unwrap());
                    } else {
                        merged.push(incoming.next().unwrap());
                    }
                }
                (Some(_), None) => {
                    merged.extend(existing);
                    break;
                }
                (None, _) => {
                    merged.extend(incoming);
                    break;
                }
            }
        }
        self.events = merged;
    }

    /// Borrow all events — no clone of the master list.
    pub fn events(&self) -> &[Event] {
        &self.events
    }

    /// Sorted list of all known service names.
    pub fn get_services(&self) -> Vec<String> {
        self.services.iter().cloned().collect()
    }

}

impl Default for LogEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_engine_add_and_retrieve_events() {
        let mut engine = LogEngine::new();
        let event = Event::builder()
            .timestamp(Utc::now())
            .level(LogLevel::Info)
            .message("test".to_string())
            .service("test-service".to_string())
            .build()
            .unwrap();

        engine.add_events(vec![event.clone()]);

        assert_eq!(engine.events().len(), 1);
        assert_eq!(engine.events()[0].message, "test");
    }

    #[test]
    fn test_engine_services_index() {
        let mut engine = LogEngine::new();
        let event1 = Event::builder()
            .timestamp(Utc::now())
            .level(LogLevel::Info)
            .message("test1".to_string())
            .service("service-a".to_string())
            .build()
            .unwrap();

        let event2 = Event::builder()
            .timestamp(Utc::now())
            .level(LogLevel::Info)
            .message("test2".to_string())
            .service("service-b".to_string())
            .build()
            .unwrap();

        engine.add_events(vec![event1, event2]);

        let services = engine.get_services();
        assert!(services.contains(&"service-a".to_string()));
        assert!(services.contains(&"service-b".to_string()));
    }
}
