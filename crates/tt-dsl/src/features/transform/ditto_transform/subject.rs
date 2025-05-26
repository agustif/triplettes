//! Subject ditto token transformation
//!
//! This module handles the transformation of subject ditto tokens (`_`)
//! into their expanded values using the previously seen subject.

use super::common::is_ditto_subject;
use alloc::string::String;

/// Attempts to transform a line with a ditto subject token.
///
/// If the line begins with a ditto token (`_`), this function replaces it
/// with the last subject from the normalizer state.
///
/// # Arguments
///
/// * `line` - The input line to check for ditto token
/// * `last_subject` - The last subject seen by the normalizer
///
/// # Returns
///
/// * `Some(line)` - The transformed line with ditto subject expanded
/// * `None` - If no ditto token was present or expansion is not possible
pub(crate) fn try_transform_ditto_subject(
    line: &str,
    last_subject: Option<&String>,
) -> Option<String> {
    let trimmed = line.trim();

    // Check if line starts with ditto token
    if !is_ditto_subject(trimmed) {
        return None;
    }

    // We need a previous subject to expand the ditto
    let previous = last_subject?;

    // Replace the ditto token with the previous subject
    let result = replace_ditto_subject(trimmed, previous);

    Some(result)
}

/// Replaces the ditto subject token with the previous subject.
fn replace_ditto_subject(line: &str, previous_subject: &str) -> String {
    // Find the position of the first non-whitespace character
    let start_pos = line.find('_').unwrap_or(0);
    let end_pos = start_pos + 1;

    // Replace the ditto token with the previous subject
    let mut result = String::with_capacity(line.len() + previous_subject.len());
    result.push_str(&line[..start_pos]);
    result.push_str(previous_subject);
    result.push_str(&line[end_pos..]);

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_replace_ditto_subject() {
        assert_eq!(
            replace_ditto_subject("_ | name | Alice", "user"),
            "user | name | Alice"
        );
        assert_eq!(
            replace_ditto_subject("  _  | name | Alice", "user"),
            "  user  | name | Alice"
        );
    }

    #[test]
    fn test_transform_ditto_subject() {
        let last_subject = Some(String::from("user"));

        // Valid ditto expansion
        assert_eq!(
            try_transform_ditto_subject("_ | name | Alice", last_subject.as_ref()),
            Some(String::from("user | name | Alice"))
        );

        // No ditto token
        assert_eq!(
            try_transform_ditto_subject("other | name | Alice", last_subject.as_ref()),
            None
        );

        // No previous subject
        assert_eq!(try_transform_ditto_subject("_ | name | Alice", None), None);
    }
}
