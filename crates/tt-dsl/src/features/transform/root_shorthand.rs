//! Root subject shorthand transformation for DSL
//!
//! This module provides functionality for transforming lines with a single
//! delimiter (| or =) into full triples with an implicit root subject.

use crate::features::config::root_config::RootConfig;
use alloc::string::String;
use tt_core::{Triple, Value};

/// Type alias for key-value split result to reduce type complexity
type KeyValuePair<'a> = (&'a str, &'a str);

/// Attempts to transform a line as a root-subject shorthand.
///
/// This handles two formats:
/// - `key | value` -> `<root> | key | value`
/// - `key = value` -> `<root> | key | value` (unless strict_pipe=true)
///
/// Returns None if the line doesn't match the shorthand pattern.
pub(crate) fn try_transform_shorthand(line: &str, config: &RootConfig) -> Option<Triple> {
    // Skip non-shorthand lines
    if !is_potential_shorthand(line) {
        return None;
    }

    // Find and validate the delimiter
    let delim = find_valid_delimiter(line, config.is_strict_pipe())?;

    // Extract key and value
    let (key, value) = split_key_value(line, delim)?;

    // Create a new triple with the root subject
    Some(create_shorthand_triple(config.subject(), key, value))
}

/// Checks if a line is potentially a shorthand line.
///
/// Returns false for comments, headers, and empty lines.
fn is_potential_shorthand(line: &str) -> bool {
    let line = line.trim();
    !(line.is_empty() || line.starts_with('@') || line.starts_with('#'))
}

/// Finds the delimiter in the line if it's valid for shorthand.
///
/// Returns the delimiter character if it's valid, otherwise None.
fn find_valid_delimiter(line: &str, strict_pipe: bool) -> Option<char> {
    let pipe_count = line.matches('|').count();
    let eq_count = line.matches('=').count();

    match (pipe_count, eq_count) {
        (1, 0) => Some('|'),
        (0, 1) if !strict_pipe => Some('='),
        _ => None, // Multiple delimiters or none found
    }
}

/// Splits a line into key and value parts using the specified delimiter.
///
/// Returns None if either part is empty or the key contains a delimiter.
fn split_key_value(line: &str, delim: char) -> Option<KeyValuePair<'_>> {
    let mut parts = line.splitn(2, delim);
    let key = parts.next()?.trim();
    let value = parts.next()?.trim();

    // Validate key and value
    if key.is_empty() || value.is_empty() {
        return None;
    }

    // If the key contains another key/value delimiter, this isn't a shorthand
    if key.contains('|') || key.contains('=') {
        return None;
    }

    Some((key, value))
}

/// Creates a triple from root subject, key, and value.
fn create_shorthand_triple(root_subject: &str, key: &str, value: &str) -> Triple {
    Triple::new(
        String::from(root_subject),
        String::from(key),
        Value::Str(String::from(value)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pipe_shorthand() {
        let config = RootConfig::default();
        let line = "host | localhost";

        let triple = try_transform_shorthand(line, &config).unwrap();
        assert_eq!(triple.subject, "config");
        assert_eq!(triple.predicate, "host");
        assert_eq!(triple.object, Value::Str("localhost".into()));
    }

    #[test]
    fn test_equals_shorthand() {
        let config = RootConfig::new("app.settings");
        let line = "port = 8080";

        let triple = try_transform_shorthand(line, &config).unwrap();
        assert_eq!(triple.subject, "app.settings");
        assert_eq!(triple.predicate, "port");
        assert_eq!(triple.object, Value::Str("8080".into()));
    }

    #[test]
    fn test_equals_with_strict_pipe() {
        let config = RootConfig::with_options("config", true);
        let line = "debug = true";

        // With strict_pipe=true, equals delimiter should be rejected
        assert!(try_transform_shorthand(line, &config).is_none());
    }

    #[test]
    fn test_not_shorthand() {
        let config = RootConfig::default();

        // Normal triple
        assert!(try_transform_shorthand("user | name | Alice", &config).is_none());

        // Multiple delimiters
        assert!(try_transform_shorthand("key = value | extra", &config).is_none());

        // No delimiter
        assert!(try_transform_shorthand("just plain text", &config).is_none());

        // Comment line
        assert!(try_transform_shorthand("# This is a comment", &config).is_none());

        // Header line
        assert!(try_transform_shorthand("@prefix p = https://example.com/", &config).is_none());
    }
}
