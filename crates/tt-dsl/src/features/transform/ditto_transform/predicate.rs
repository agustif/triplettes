//! Predicate ditto token transformation
//!
//! This module handles the transformation of predicate ditto tokens (`/`)
//! into their expanded values using the previously seen predicate.

use super::common::is_ditto_predicate;
use alloc::string::String;
use alloc::vec::Vec;

/// Attempts to transform a line with a ditto predicate token.
///
/// If the predicate part contains a ditto token (`/`), this function replaces it
/// with the last predicate from the normalizer state.
///
/// # Arguments
///
/// * `line` - The input line to check for ditto token
/// * `last_predicate` - The last predicate seen by the normalizer
///
/// # Returns
///
/// * `Some(line)` - The transformed line with ditto predicate expanded
/// * `None` - If no ditto token was present or expansion is not possible
pub(crate) fn try_transform_ditto_predicate(
    line: &str,
    _subject: &str,
    last_predicate: Option<&String>,
) -> Option<String> {
    // Split the line into parts to isolate the predicate section
    let parts: Vec<&str> = line.splitn(3, '|').collect();
    if parts.len() < 2 {
        return None;
    }

    let predicate_part = parts[1].trim();

    // Check if predicate is a ditto token
    if !is_ditto_predicate(predicate_part) {
        return None;
    }

    // We need a previous predicate to expand the ditto
    let previous = last_predicate?;

    // Replace the ditto token with the previous predicate
    let result = replace_ditto_predicate(line, previous);

    Some(result)
}

/// Replaces the ditto predicate token with the previous predicate.
fn replace_ditto_predicate(line: &str, previous_predicate: &str) -> String {
    // Split the line to isolate parts around the predicate
    let parts: Vec<&str> = line.splitn(3, '|').collect();
    if parts.len() < 3 {
        return String::from(line); // Shouldn't happen, but handle gracefully
    }

    // Get the subject and object parts
    let subject_part = parts[0];
    let object_part = parts[2];

    // Calculate how much whitespace to add around the predicate
    let prefix_space = parts[1].len() - parts[1].trim_start().len();
    let suffix_space = parts[1].len() - parts[1].trim_end().len();

    // Recreate the string with the same whitespace pattern
    let first_pipe = "|";
    let second_pipe = "|";

    // Generate appropriate whitespace padding
    let prefix_whitespace = " ".repeat(prefix_space);
    let suffix_whitespace = " ".repeat(suffix_space);

    // Build the new string with the same spacing as the original
    alloc::format!(
        "{}{}{}{}{}{}{}",
        subject_part,
        first_pipe,
        prefix_whitespace,
        previous_predicate,
        suffix_whitespace,
        second_pipe,
        object_part
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_replace_ditto_predicate() {
        assert_eq!(
            replace_ditto_predicate("user | / | Alice", "name"),
            "user | name | Alice"
        );
        assert_eq!(
            replace_ditto_predicate("user  |  /  |  Alice", "name"),
            "user  |  name  |  Alice"
        );
        // Test asymmetrical spacing
        assert_eq!(
            replace_ditto_predicate("user|   / |Alice", "name"),
            "user|   name |Alice"
        );
        // Test no spacing
        assert_eq!(
            replace_ditto_predicate("user|/|Alice", "name"),
            "user|name|Alice"
        );
    }

    #[test]
    fn test_transform_ditto_predicate() {
        let last_predicate = Some(String::from("name"));

        // Valid ditto expansion
        assert_eq!(
            try_transform_ditto_predicate("user | / | Alice", "user", last_predicate.as_ref()),
            Some(String::from("user | name | Alice"))
        );

        // With different spacing
        assert_eq!(
            try_transform_ditto_predicate("user  |  /  |  Alice", "user", last_predicate.as_ref()),
            Some(String::from("user  |  name  |  Alice"))
        );

        // No ditto token
        assert_eq!(
            try_transform_ditto_predicate("user | age | 30", "user", last_predicate.as_ref()),
            None
        );

        // No previous predicate
        assert_eq!(
            try_transform_ditto_predicate("user | / | Alice", "user", None),
            None
        );
    }
}
