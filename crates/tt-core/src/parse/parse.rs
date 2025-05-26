use super::unescape::unescape;
use crate::{coerce_enhanced, triple, InvalidTripleError, Result, Triple};

/// Parse a single line into a Triple
/// Format: "subject | predicate | object"
///
/// This function handles parsing a line of text in the Triplettes format,
/// which consists of three parts separated by pipe characters.
/// It also processes escape sequences like `\|`, `\\`, and `\n`.
///
/// # Examples
///
/// ```
/// use tt_core::parse_line;
///
/// let line = "user | name | Alice";
/// let triple = parse_line(line).unwrap();
/// assert_eq!(triple.subject, "user");
/// assert_eq!(triple.predicate, "name");
/// assert_eq!(triple.object.to_string(), "Alice");
/// ```
///
/// # Errors
///
/// Returns an error if:
/// - The line is empty
/// - The line does not contain exactly two pipe characters
/// - The line contains invalid escape sequences
pub fn parse_line(line: &str) -> Result<Triple> {
    // Only trim ASCII spaces from the start and end of the line
    // This preserves control characters like \r in the content
    let line = line.trim_matches(' ');

    // Skip empty lines
    if line.is_empty() {
        return Err(InvalidTripleError::EmptyLine.into());
    }

    // ---------------------------------------------
    // SIMD-accelerated triple extraction
    // ---------------------------------------------
    
    // Extract the three parts using SIMD-optimized search
    match crate::parse::extract_triple_parts(line) {
        Ok((subject_raw, predicate_raw, object_raw)) => {
            // Extract and process subject
            // Only trim ASCII spaces (not all whitespace) to preserve control characters
            let subject_trimmed = subject_raw.trim_matches(' ');
            if subject_trimmed.is_empty() {
                return Err(InvalidTripleError::EmptySubject.into());
            }
            let subject = unescape(subject_trimmed)?;

            // Extract and process predicate
            // Only trim ASCII spaces (not all whitespace) to preserve control characters
            let predicate_trimmed = predicate_raw.trim_matches(' ');
            if predicate_trimmed.is_empty() {
                return Err(InvalidTripleError::EmptyPredicate.into());
            }
            let predicate = unescape(predicate_trimmed)?;

            // Extract and process object
            // First check if the raw object is syntactically empty before trimming
            if object_raw.is_empty() {
                return Err(InvalidTripleError::EmptyObject.into());
            }
            
            // Only trim ASCII spaces (not all whitespace) to preserve control characters
            let object_trimmed = object_raw.trim_matches(' ');
            
            // Handle the special case where the object is all spaces
            // We'll keep it as a single space character rather than treating it as empty
            let object_str = if object_trimmed.is_empty() {
                // Object is all spaces - preserve as a single space
                " ".to_string()
            } else {
                // Normal case - unescape the trimmed object
                unescape(object_trimmed)?
            };

            // Apply type coercion to detect appropriate scalar types
            let object = coerce_enhanced(&object_str);

            Ok(triple!(subject, predicate, object))
        },
        // Handle error cases based on pipe count
        Err(pipe_count) => match pipe_count {
            0 => Err(InvalidTripleError::MissingPipe.into()),
            1 => Err(InvalidTripleError::TooFewComponents.into()),
            _ => Err(InvalidTripleError::TooManyComponents.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Value;

    /// Assert that a string parses into the expected triple components (string object)
    macro_rules! assert_parse_ok {
        ($input:expr, $subject:expr, $predicate:expr, $object:expr) => {
            let triple = parse_line($input).unwrap();
            assert_eq!(triple.subject, $subject);
            assert_eq!(triple.predicate, $predicate);
            assert_eq!(triple.object, Value::Str($object.into()));
        };
    }

    /// Assert that a string fails to parse
    macro_rules! assert_parse_err {
        ($input:expr) => {
            assert!(parse_line($input).is_err());
        };
    }

    #[test]
    fn test_basic_parse() {
        assert_parse_ok!("user | name | Alice", "user", "name", "Alice");
    }

    #[test]
    fn test_whitespace_handling() {
        assert_parse_ok!("  user  |  name  |  Alice  ", "user", "name", "Alice");
    }

    #[test]
    fn test_value_coercion() {
        // Test integer coercion
        let triple = parse_line("user | age | 42").unwrap();
        assert_eq!(triple.object, Value::Int(42));

        // Test float coercion
        let triple = parse_line("user | height | 5.9").unwrap();
        assert_eq!(triple.object, Value::Float(5.9));

        // Test boolean coercion
        let triple = parse_line("user | active | true").unwrap();
        assert_eq!(triple.object, Value::Bool(true));

        // Test null coercion
        let triple = parse_line("user | data | null").unwrap();
        assert_eq!(triple.object, Value::Null);

        // Test wrapped types
        let triple = parse_line("user | score | i(100)").unwrap();
        assert_eq!(triple.object, Value::Int(100));

        let triple = parse_line("user | rate | f(2.5)").unwrap();
        assert_eq!(triple.object, Value::Float(2.5));
    }

    #[test]
    fn test_invalid_format() {
        assert_parse_err!("user name Alice");
        assert_parse_err!("user | name");
        assert_parse_err!("");
    }
    
    #[test]
    fn test_whitespace_object() {
        // A single space should be preserved as a space, not treated as empty
        let triple = parse_line("subject | predicate |  ").unwrap();
        assert_eq!(triple.object, Value::Str(" ".into()));
        
        // Multiple spaces should also be preserved as a single space
        let triple = parse_line("subject | predicate |      ").unwrap();
        assert_eq!(triple.object, Value::Str(" ".into()));
    }

    #[test]
    fn test_pipe_count_errors() {
        use crate::{Error, InvalidTripleError};

        // No pipes
        let result = parse_line("user name Alice");
        assert!(matches!(
            result,
            Err(Error::InvalidTriple(InvalidTripleError::MissingPipe))
        ));

        // One pipe (too few components)
        let result = parse_line("user | name");
        assert!(matches!(
            result,
            Err(Error::InvalidTriple(InvalidTripleError::TooFewComponents))
        ));

        // Too many pipes
        let result = parse_line("user | name | value | extra");
        assert!(matches!(
            result,
            Err(Error::InvalidTriple(InvalidTripleError::TooManyComponents))
        ));
        
        // Edge case - pipe at end
        let result = parse_line("user | predicate | object |");
        assert!(matches!(
            result,
            Err(Error::InvalidTriple(InvalidTripleError::TooManyComponents))
        ));
    }

    #[test]
    fn test_with_escapes() {
        // We don't escape @ in our spec
        assert_parse_ok!(
            "user | email | alice@example.com",
            "user",
            "email",
            "alice@example.com"
        );

        // Test escaped pipe characters
        assert_parse_ok!(
            r"config | key | value\|with\|pipes",
            "config",
            "key",
            "value|with|pipes"
        );
    }

    #[test]
    fn test_with_newlines() {
        assert_parse_ok!(
            r"text | content | line1\nline2",
            "text",
            "content",
            "line1\nline2"
        );
    }

    #[test]
    fn test_control_characters() {
        // Test with carriage return (the character that caused the fuzzer issue)
        let line = "text | content | value\rwith\rcarriage\rreturns";
        let triple = parse_line(line).unwrap();
        assert_eq!(triple.subject, "text");
        assert_eq!(triple.predicate, "content");
        assert_eq!(triple.object, Value::Str("value\rwith\rcarriage\rreturns".into()));
        
        // Test with null byte
        let line = "text | content | value\0with\0null\0bytes";
        let triple = parse_line(line).unwrap();
        assert_eq!(triple.subject, "text");
        assert_eq!(triple.predicate, "content");
        assert_eq!(triple.object, Value::Str("value\0with\0null\0bytes".into()));
        
        // Test with mixed control characters
        let line = "sub\rject | pre\0dicate | ob\rject\0with\tmixed\rchars";
        let triple = parse_line(line).unwrap();
        assert_eq!(triple.subject, "sub\rject");
        assert_eq!(triple.predicate, "pre\0dicate");
        assert_eq!(triple.object, Value::Str("ob\rject\0with\tmixed\rchars".into()));
        
        // Test specifically with the pattern that caused the fuzzer issue
        let line = "p | l \nse | t)\0(1e[*\r";
        let triple = parse_line(line).unwrap();
        assert_eq!(triple.subject, "p");
        assert_eq!(triple.predicate, "l \nse");
        assert_eq!(triple.object, Value::Str("t)\0(1e[*\r".into()));
    }

    #[test]
    fn test_invalid_escape() {
        assert_parse_err!(r"user | name | Alice\x");
    }

    #[test]
    fn test_specific_error_types() {
        use crate::{Error, InvalidEscapeError, InvalidTripleError};

        // Test empty line error
        let result = parse_line("");
        assert!(matches!(
            result,
            Err(Error::InvalidTriple(InvalidTripleError::EmptyLine))
        ));

        // Test empty subject error
        let result = parse_line(" | predicate | object");
        assert!(matches!(
            result,
            Err(Error::InvalidTriple(InvalidTripleError::EmptySubject))
        ));

        // Test empty predicate error
        let result = parse_line("subject |  | object");
        assert!(matches!(
            result,
            Err(Error::InvalidTriple(InvalidTripleError::EmptyPredicate))
        ));

        // Test empty object error
        let result = parse_line("subject | predicate | ");
        assert!(matches!(
            result,
            Err(Error::InvalidTriple(InvalidTripleError::EmptyObject))
        ));

        // Test too few components error
        let result = parse_line("subject | predicate");
        assert!(matches!(
            result,
            Err(Error::InvalidTriple(InvalidTripleError::TooFewComponents))
        ));

        // Test invalid escape character error
        let result = parse_line(r"subject | predicate | obj\xect");
        assert!(matches!(
            result,
            Err(Error::InvalidEscape(InvalidEscapeError::InvalidCharacter(
                'x'
            )))
        ));

        // Test trailing backslash error
        let result = parse_line(r"subject | predicate | object\");
        assert!(matches!(
            result,
            Err(Error::InvalidEscape(InvalidEscapeError::TrailingBackslash))
        ));
    }
}
