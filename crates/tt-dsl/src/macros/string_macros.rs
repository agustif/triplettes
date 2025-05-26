//! String manipulation macros
//!
//! This module contains macros to simplify common string operations
//! used throughout the DSL processing.

/// Trims whitespace from a string
///
/// # Examples
///
/// ```
/// use tt_dsl::trim_ws;
///
/// assert_eq!(trim_ws!("  hello  "), "hello");
/// ```
#[macro_export]
macro_rules! trim_ws {
    ($s:expr) => {
        $s.trim()
    };
}

/// Checks if a string is empty or starts with a comment character
///
/// # Examples
///
/// ```
/// use tt_dsl::is_empty_or_comment;
///
/// assert!(is_empty_or_comment!(""));
/// assert!(is_empty_or_comment!("  "));
/// assert!(is_empty_or_comment!("# comment"));
/// assert!(!is_empty_or_comment!("content"));
/// ```
#[macro_export]
macro_rules! is_empty_or_comment {
    ($s:expr) => {{
        let s = $s.trim();
        s.is_empty() || s.starts_with('#')
    }};
}

/// Canonicalizes whitespace in a string by trimming and replacing multiple spaces with a single space
///
/// # Examples
///
/// ```
/// use tt_dsl::canon_ws;
///
/// assert_eq!(canon_ws!("  hello    world  "), "hello world");
/// ```
#[macro_export]
macro_rules! canon_ws {
    ($s:expr) => {{
        let mut result = String::with_capacity($s.len());
        let mut last_was_space = false;

        for c in $s.trim().chars() {
            if c.is_whitespace() {
                if !last_was_space {
                    result.push(' ');
                    last_was_space = true;
                }
            } else {
                result.push(c);
                last_was_space = false;
            }
        }

        result
    }};
}
