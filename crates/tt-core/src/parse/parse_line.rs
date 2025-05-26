use crate::{coerce_enhanced, triple, InvalidTripleError, Result, Triple};
use crate::parse::unescape::unescape;

/// Extract the subject, predicate, and object from a line by finding unescaped pipe delimiters.
/// 
/// This is the scalar fallback implementation used when SIMD is not enabled.
/// 
/// Returns:
/// * `Ok((subject, predicate, object))` - Triple components if exactly two pipes found
/// * `Err(0)` - No pipes found
/// * `Err(1)` - Only one pipe found (missing component)
/// * `Err(3)` - Too many pipes found
#[cfg(not(feature = "simd"))]
pub(crate) fn extract_triple_parts_scalar(line: &str) -> core::result::Result<(&str, &str, &str), usize> {
    // Try fast path with memchr first (for strings without escapes)
    if !line.contains('\\') {
        if let Some((p1, p2)) = crate::parse::find_two_pipes(line.as_bytes()) {
            // Safety: We know pipe characters are on UTF-8 boundaries
            return Ok((
                &line[..p1],
                &line[p1 + 1..p2],
                &line[p2 + 1..]
            ));
        }
    }
    
    // Fallback: scan with escape handling
    // Use a small array on stack to avoid allocation in the common case
    let mut pipe_positions = [0usize; 3];
    let mut count = 0;
    let mut in_escape = false;
    
    for (i, c) in line.char_indices() {
        if in_escape {
            in_escape = false;
            continue;
        }
        
        match c {
            '\\' => in_escape = true,
            '|' => {
                if count < 3 {
                    pipe_positions[count] = i;
                }
                count += 1;
                if count > 2 {
                    return Err(3); // Too many pipes
                }
            },
            _ => {}
        }
    }
    
    // Check pipe count
    match count {
        0 => Err(0),
        1 => Err(1),
        2 => {
            // Exactly two pipes - extract the three components
            let p1 = pipe_positions[0];
            let p2 = pipe_positions[1];
            
            Ok((
                &line[..p1],
                &line[p1 + 1..p2],
                &line[p2 + 1..]
            ))
        },
        _ => Err(3), // Using 3 as marker for "too many"
    }
}

/// Parse a single line into a Triple
/// Format: "subject | predicate | object"
///
/// This function handles parsing a line of text in the Triplettes format,
/// which consists of three parts separated by pipe characters.
/// It also processes escape sequences like `\|`, `\\`, and `\n`.
///
/// Control characters are preserved, ensuring lossless roundtrip serialization.
/// Whitespace-only objects are preserved as a single space.
pub fn parse_line(line: &str) -> Result<Triple> {
    // Only trim leading spaces from the line, but keep trailing spaces
    // This preserves control characters like \r and trailing spaces
    let line = line.trim_start_matches(' ');

    // Skip empty lines
    if line.is_empty() {
        return Err(InvalidTripleError::EmptyLine.into());
    }

    // Use the appropriate implementation based on feature flags
    let parts_res = {
        #[cfg(feature = "simd")]
        {
            crate::parse::extract_triple_parts(line)
        }
        #[cfg(not(feature = "simd"))]
        {
            extract_triple_parts_scalar(line)
        }
    };

    // Extract the three parts by finding unescaped pipe characters
    match parts_res {
        Ok((subject_raw, predicate_raw, object_raw)) => {
            // Process subject
            let subject_trimmed = subject_raw.trim_matches(' ');
            if subject_trimmed.is_empty() {
                return Err(InvalidTripleError::EmptySubject.into());
            }
            let subject = unescape(subject_trimmed)?;
            
            // Process predicate
            let predicate_trimmed = predicate_raw.trim_matches(' ');
            if predicate_trimmed.is_empty() {
                return Err(InvalidTripleError::EmptyPredicate.into());
            }
            let predicate = unescape(predicate_trimmed)?;
            
            // Process object
            let object_raw = object_raw; // Explicit binding for clarity
            
            // Check if object is empty (no characters after last pipe)
            // or if it's only whitespace (just spaces after last pipe)
            if object_raw.is_empty() {
                return Err(InvalidTripleError::EmptyObject.into());
            }
            
            // Spec: remove leading padding that sits right after the pipe,
            // but preserve any significant trailing blanks for round-trip fidelity
            let object_trimmed = object_raw.trim_start_matches(' ');
            
            // Special handling for whitespace-only objects
            let object_str = if object_trimmed.is_empty() {
                // If the object is all spaces, preserve as a single space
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
        Err(count) => match count {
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
        assert_parse_ok!("  user  |  name  |  Alice  ", "user", "name", "Alice  ");
    }

    #[test]
    fn test_whitespace_object() {
        // A single space after pipe
        let triple = parse_line("subject | predicate | ").unwrap();
        assert_eq!(triple.subject, "subject");
        assert_eq!(triple.predicate, "predicate");
        assert_eq!(triple.object, Value::Str(" ".into()));
        
        // Multiple spaces after pipe
        let triple2 = parse_line("subject | predicate |      ").unwrap();
        assert_eq!(triple2.subject, "subject");
        assert_eq!(triple2.predicate, "predicate");
        assert_eq!(triple2.object, Value::Str(" ".into()));
        
        // No spaces after pipe - should error as empty object
        assert_parse_err!("subject | predicate |");
    }

    #[test]
    fn test_control_characters() {
        // Test with carriage return (the character that caused the fuzzer issue)
        let triple = parse_line("text | content | value\rwith\rcarriage\rreturns").unwrap();
        assert_eq!(triple.subject, "text");
        assert_eq!(triple.predicate, "content");
        assert_eq!(triple.object, Value::Str("value\rwith\rcarriage\rreturns".into()));
        
        // Test with null byte
        let triple = parse_line("text | content | value\0with\0null\0bytes").unwrap();
        assert_eq!(triple.subject, "text");
        assert_eq!(triple.predicate, "content");
        assert_eq!(triple.object, Value::Str("value\0with\0null\0bytes".into()));
    }

    #[test]
    fn test_with_escapes() {
        // Test escaped pipe characters
        assert_parse_ok!(
            r"config | key | value\|with\|pipes",
            "config",
            "key",
            "value|with|pipes"
        );
        
        // Test escaped backslashes
        assert_parse_ok!(
            r"config | path | data\\test",
            "config",
            "path",
            r"data\test"
        );
        
        // Test escaped newlines
        assert_parse_ok!(
            r"text | content | line1\nline2",
            "text",
            "content",
            "line1\nline2"
        );
    }

    #[test]
    fn test_value_coercion() {
        // With strict coercion (default), numbers stay as strings
        #[cfg(not(feature = "implicit-numbers"))]
        {
            // Test numeric strings
            let triple = parse_line("user | age | 42").unwrap();
            assert_eq!(triple.object, Value::Str("42".into()));

            // Test float strings
            let triple = parse_line("user | height | 5.9").unwrap();
            assert_eq!(triple.object, Value::Str("5.9".into()));
        }

        // Boolean coercion is always enabled (per spec)
        let triple = parse_line("user | active | true").unwrap();
        assert_eq!(triple.object, Value::Bool(true));

        // Null coercion is always enabled (per spec)
        let triple = parse_line("user | data | null").unwrap();
        assert_eq!(triple.object, Value::Null);

        // Explicit wrappers are always honored
        let triple = parse_line("user | score | i(100)").unwrap();
        assert_eq!(triple.object, Value::Int(100));

        let triple = parse_line("user | rate | f(2.5)").unwrap();
        assert_eq!(triple.object, Value::Float(2.5));
    }
}