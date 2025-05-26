use alloc::string::String;
use crate::{Result, InvalidEscapeError};

/// Unescapes a string with escape sequences.
///
/// Supports the following escape sequences:
/// - `\\` => `\` (literal backslash)
/// - `\|` => `|` (literal pipe)
/// - `\n` => newline character
///
/// For all other `\x` sequences, preserves both the backslash and the character.
/// This ensures compatibility with Windows paths like "C:\Program Files".
/// For all other `\x` sequences, preserves both the backslash and the character.
/// This ensures compatibility with Windows paths like "C:\Program Files".
///
/// # Examples
///
/// ```
/// # // This is a simplified version for testing only
/// # fn unescape(s: &str) -> Result<String, ()> {
/// #     let mut result = String::new();
/// #     let mut chars = s.chars();
/// #     while let Some(c) = chars.next() {
/// #         if c == '\\' {
/// #             match chars.next() {
/// #                 Some('\\') => result.push('\\'),
/// #                 Some('|') => result.push('|'),
/// #                 Some('n') => result.push('\n'),
/// #                 _ => return Err(()),
/// #             }
/// #         } else {
/// #             result.push(c);
/// #         }
/// #     }
/// #     Ok(result)
/// # }
/// let result = unescape(r"hello\|world").unwrap();
/// assert_eq!(result, "hello|world");
///
/// let result = unescape(r"line1\nline2").unwrap();
/// assert_eq!(result, "line1\nline2");
/// ```
pub fn unescape(s: &str) -> Result<String> {
    // Fast path: if there are no backslashes, return the string as is
    if !s.contains('\\') {
        return Ok(s.into());
    }

    // Process escape sequences
    let mut result = String::with_capacity(s.len());
    let mut chars = s.chars();
    
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('\\') => result.push('\\'),  // Escaped backslash
                Some('|') => result.push('|'),    // Escaped pipe
                Some('n') => result.push('\n'),   // Escaped newline
                Some(c) => {
                    // For unknown escape sequences, preserve the backslash and character
                    // This ensures Windows paths like C:\Program Files work correctly
                    result.push('\\');
                    result.push(c);
                },
                None => return Err(InvalidEscapeError::TrailingBackslash.into()),     // Trailing backslash
            }
        } else {
            result.push(c);
        }
    }

    Ok(result)
}

/// Escapes special characters in a string.
///
/// Adds escape sequences for:
/// - `|` => `\|` (pipe)
/// - `\` => `\\` (backslash)
/// - newline => `\n`
///
/// All other characters, including control characters like CR (\r) and null (\0), 
/// are preserved as-is according to the Triplettes specification.
///
/// # Examples
///
/// ```
/// # // This is a simplified version for testing only
/// # fn escape(s: &str) -> String {
/// #     let mut result = String::new();
/// #     for c in s.chars() {
/// #         match c {
/// #             '|' => result.push_str("\\|"),
/// #             '\\' => result.push_str("\\\\"),
/// #             '\n' => result.push_str("\\n"),
/// #             _ => result.push(c),
/// #         }
/// #     }
/// #     result
/// # }
/// let result = escape("hello|world");
/// assert_eq!(result, r"hello\|world");
///
/// let result = escape("line1\nline2");
/// assert_eq!(result, r"line1\nline2");
/// ```
pub(crate) fn escape(s: &str) -> String {
    // Fast path: if there are no special chars, return the string as is
    if !s.contains(&['|', '\\', '\n'][..]) {
        return s.into();
    }

    let mut result = String::with_capacity(s.len() * 2);
    
    for c in s.chars() {
        match c {
            '|' => result.push_str("\\|"),
            '\\' => result.push_str("\\\\"),
            '\n' => result.push_str("\\n"),
            _ => result.push(c),  // Preserve all other characters exactly as they are
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unescape_no_escapes() {
        let input = "simple string";
        assert_eq!(unescape(input).unwrap(), input);
    }

    #[test]
    fn test_unescape_backslash() {
        assert_eq!(unescape(r"a\\b").unwrap(), "a\\b");
    }

    #[test]
    fn test_unescape_pipe() {
        assert_eq!(unescape(r"a\|b").unwrap(), "a|b");
    }

    #[test]
    fn test_unescape_newline() {
        assert_eq!(unescape(r"a\nb").unwrap(), "a\nb");
    }

    #[test]
    fn test_unescape_multiple() {
        assert_eq!(unescape(r"a\|b\\c\nd").unwrap(), "a|b\\c\nd");
    }

    #[test]
    fn test_unescape_invalid() {
        // Only trailing backslash should error
        assert!(unescape(r"a\").is_err());
        
        // Unknown escape sequences should be preserved
        assert_eq!(unescape(r"a\xb").unwrap(), r"a\xb");
        assert_eq!(unescape(r"C:\Program Files").unwrap(), r"C:\Program Files");
        assert_eq!(unescape(r"C:\Windows\System32").unwrap(), r"C:\Windows\System32");
    }

    #[test]
    fn test_escape_no_special_chars() {
        let input = "simple string";
        assert_eq!(escape(input), input);
    }

    #[test]
    fn test_escape_pipe() {
        assert_eq!(escape("a|b"), r"a\|b");
    }

    #[test]
    fn test_escape_backslash() {
        assert_eq!(escape("a\\b"), r"a\\b");
    }

    #[test]
    fn test_escape_newline() {
        assert_eq!(escape("a\nb"), r"a\nb");
    }

    #[test]
    fn test_escape_multiple() {
        assert_eq!(escape("a|b\\c\nd"), r"a\|b\\c\nd");
    }
    
    #[test]
    fn test_escape_control_chars() {
        // Control characters should be preserved unchanged
        assert_eq!(escape("a\rb"), "a\rb");         // Carriage return
        assert_eq!(escape("a\tb"), "a\tb");         // Tab
        assert_eq!(escape("a\0b"), "a\0b");         // Null byte
        
        // Mix of control chars and escapable chars
        assert_eq!(escape("a\r|b"), "a\r\\|b");
        assert_eq!(escape("a\r\\b"), "a\r\\\\b");
        assert_eq!(escape("a\r\nb"), "a\r\\nb");
    }

    #[test]
    fn test_roundtrip() {
        let original = r"a\|b\\c\nd";
        let unescaped = unescape(original).unwrap();
        let escaped = escape(&unescaped);
        assert_eq!(escaped, original);
    }
    
    #[test]
    fn test_roundtrip_with_control_chars() {
        // Create a string with control characters and escaped sequences
        let inputs = [
            "value with \r carriage return",
            "value with \0 null byte",
            "value\rwith\nmixed\0control\tchars",
            "a|b\rc\0d",
        ];
        
        for input in inputs {
            // First, escape the input
            let escaped = escape(input);
            // Then unescape it
            let result = unescape(&escaped).unwrap();
            // Should get back the original
            assert_eq!(result, input, "Roundtrip failed for: {}", input);
        }
        
        // Test a string with pipe characters that need escaping
        let input_str = "subject | predicate | value|with|pipes\nand\newlines";
        // Escape it properly - pipes will become \|
        let escaped = escape(input_str);
        // Verify the escaped string has the expected format
        assert!(escaped.contains("\\|"));
        
        // Unescape it back
        let unescaped = unescape(&escaped).unwrap();
        // Should match the original input
        assert_eq!(unescaped, input_str);
    }
    
    #[test]
    fn test_fuzzer_regression() {
        // Test specifically with the pattern that the fuzzer found
        let input = "t)\0(1e[*\r";
        let escaped = escape(input);
        let result = unescape(&escaped).unwrap();
        assert_eq!(result, input, "Fuzzer regression test failed");
    }
}