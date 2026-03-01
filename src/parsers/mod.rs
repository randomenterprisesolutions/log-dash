pub mod jsonl;
pub mod text;

pub use jsonl::JsonlParser;
pub use text::TextParser;

use crate::engine::parser::LogParser;

/// Registry of available parsers
pub struct ParserRegistry;

impl ParserRegistry {
    /// Get a boxed parser for the given format string.
    pub fn get_parser(format: &str) -> Option<Box<dyn LogParser>> {
        match format.to_lowercase().as_str() {
            "jsonl" | "json" => Some(Box::new(JsonlParser)),
            "log" | "txt" | "text" => Some(Box::new(TextParser::default())),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parser_registry() {
        assert!(ParserRegistry::get_parser("jsonl").is_some());
        assert!(ParserRegistry::get_parser("json").is_some());
        assert!(ParserRegistry::get_parser("log").is_some());
    }
}

