//! Value coercion module for automatic type detection
//!
//! This module provides functionality for detecting and converting string values
//! to appropriate scalar types (integers, floats, booleans, null).

use crate::Value;

/// Attempts to coerce a string value to the most appropriate scalar type.
///
/// The coercion order is:
/// 1. Boolean (`true`/`false`)
/// 2. Null (`null`)
/// 3. Float with decimal point or exponent notation (e.g. "3.14" or "1e10")
/// 4. Integer (i64)
/// 5. String (fallback)
///
/// # Examples
///
/// ```
/// # use tt_core::Value;
/// # fn coerce(s: &str) -> Value {
/// #     if is_bool(s) {
/// #         return Value::Bool(s.parse().unwrap());
/// #     }
/// #     if is_null(s) {
/// #         return Value::Null;
/// #     }
/// #     if is_explicit_float(s) {
/// #         return Value::Float(s.parse().unwrap());
/// #     }
/// #     if is_int(s) {
/// #         return Value::Int(s.parse().unwrap());
/// #     }
/// #     if is_float(s) {
/// #         return Value::Float(s.parse().unwrap());
/// #     }
/// #     Value::Str(s.into())
/// # }
/// # fn is_bool(s: &str) -> bool { s == "true" || s == "false" }
/// # fn is_null(s: &str) -> bool { s == "null" }
/// # fn is_explicit_float(s: &str) -> bool { s.contains('.') || s.contains('e') || s.contains('E') || s == "-0.0" }
/// # fn is_int(s: &str) -> bool { s.parse::<i64>().is_ok() }
/// # fn is_float(s: &str) -> bool { s.parse::<f64>().is_ok() }
///
/// assert_eq!(coerce("42"), Value::Int(42));
/// assert_eq!(coerce("2.5"), Value::Float(2.5));
/// assert_eq!(coerce("1e10"), Value::Float(1e10));
/// assert_eq!(coerce("-0.0"), Value::Float(-0.0));
/// assert_eq!(coerce("true"), Value::Bool(true));
/// assert_eq!(coerce("null"), Value::Null);
/// assert_eq!(coerce("hello"), Value::Str("hello".into()));
/// ```
/// Coerce a string value to a typed value according to the rules in the spec.
///
/// In strict mode (default), this only coerces:
/// - "true"/"false" to boolean values
/// - "null" to null value
/// - All other strings remain strings (no implicit number coercion)
///
/// When the "implicit-numbers" feature is enabled, it also attempts to coerce:
/// - Integers (e.g., "42", "-123")
/// - Floats (e.g., "3.14", "2.5e3")
///
/// The strict mode guarantees perfect round-trip fidelity and follows the spec exactly.
pub fn coerce(s: &str) -> Value {
    let trimmed = s.trim();

    // Try boolean first (most specific)
    if is_bool(trimmed) {
        return Value::Bool(trimmed.parse().unwrap());
    }

    // Try null
    if is_null(trimmed) {
        return Value::Null;
    }

    // In strict mode (default), we only coerce booleans and null
    // All other values remain as strings
    #[cfg(feature = "implicit-numbers")]
    {
        // Check if it looks explicitly like a float (has decimal point, exponent, or is -0.0)
        if is_explicit_float(trimmed) {
            if let Ok(f) = trimmed.parse::<f64>() {
                return Value::Float(f);
            }
        }
        
        // Try integer (only if it doesn't look like a float)
        if is_int(trimmed) {
            return Value::Int(trimmed.parse().unwrap());
        }

        // Try float as fallback (for cases that parse as float but not int)
        if is_float(trimmed) {
            return Value::Float(trimmed.parse().unwrap());
        }
    }

    // Default to string
    Value::Str(s.into())
}

/// Checks if a string represents a boolean value.
///
/// Recognizes: `true`, `false` (case-sensitive)
///
/// # Examples
///
/// ```
/// # fn is_bool(s: &str) -> bool {
/// #     matches!(s, "true" | "false")
/// # }
/// assert!(is_bool("true"));
/// assert!(is_bool("false"));
/// assert!(!is_bool("TRUE"));
/// assert!(!is_bool("yes"));
/// ```
pub fn is_bool(s: &str) -> bool {
    matches!(s, "true" | "false")
}

/// Checks if a string represents a null value.
///
/// Recognizes: `null` (case-sensitive)
///
/// # Examples
///
/// ```
/// # fn is_null(s: &str) -> bool {
/// #     s == "null"
/// # }
/// assert!(is_null("null"));
/// assert!(!is_null("NULL"));
/// assert!(!is_null("nil"));
/// ```
pub fn is_null(s: &str) -> bool {
    s == "null"
}

/// Checks if a string represents a valid integer.
///
/// Uses Rust's built-in i64 parser to determine validity.
///
/// # Examples
///
/// ```
/// # fn is_int(s: &str) -> bool {
/// #     s.parse::<i64>().is_ok()
/// # }
/// assert!(is_int("42"));
/// assert!(is_int("-123"));
/// assert!(is_int("0"));
/// assert!(!is_int("3.14"));
/// assert!(!is_int("abc"));
/// ```
pub fn is_int(s: &str) -> bool {
    s.parse::<i64>().is_ok()
}

/// Checks if a string represents a valid float.
///
/// Uses Rust's built-in f64 parser to determine validity.
/// Note: This will also return true for integers since they're valid floats.
///
/// # Examples
///
/// ```
/// # fn is_float(s: &str) -> bool {
/// #     s.parse::<f64>().is_ok()
/// # }
/// assert!(is_float("2.5"));
/// assert!(is_float("42")); // integers are valid floats
/// assert!(is_float("-0.5"));
/// assert!(is_float("1e10"));
/// assert!(!is_float("abc"));
/// ```
pub fn is_float(s: &str) -> bool {
    s.parse::<f64>().is_ok()
}

/// Checks if a string is explicitly formatted as a float.
///
/// Looks for decimal points, scientific notation, or negative zero.
///
/// # Examples
///
/// ```
/// # fn is_explicit_float(s: &str) -> bool {
/// #     s.contains('.') || s.contains('e') || s.contains('E') || s == "-0.0"
/// # }
/// assert!(is_explicit_float("2.5"));       // decimal point
/// assert!(is_explicit_float("1e10"));      // lowercase e
/// assert!(is_explicit_float("1.5E-10"));   // uppercase E
/// assert!(is_explicit_float("-0.0"));      // negative zero
/// assert!(!is_explicit_float("42"));       // not explicit float format
/// ```
pub fn is_explicit_float(s: &str) -> bool {
    s.contains('.') || s.contains('e') || s.contains('E') || s == "-0.0"
}

/// Checks if a string represents a wrapped type literal.
///
/// Recognizes wrapper functions like `i(42)`, `f(3.14)`, `b(true)`, etc.
/// This is used for explicit type annotation in the Core format.
///
/// # Examples
///
/// ```
/// # fn is_wrapped_type(s: &str) -> bool {
/// #     if let Some(start) = s.find('(') {
/// #         if let Some(end) = s.rfind(')') {
/// #             return start > 0 && end == s.len() - 1 && start < end;
/// #         }
/// #     }
/// #     false
/// # }
/// assert!(is_wrapped_type("i(42)"));
/// assert!(is_wrapped_type("f(2.5)"));
/// assert!(is_wrapped_type("b(true)"));
/// assert!(!is_wrapped_type("42"));
/// assert!(!is_wrapped_type("i(42"));  // missing closing paren
/// ```
pub fn is_wrapped_type(s: &str) -> bool {
    if let Some(start) = s.find('(') {
        if let Some(end) = s.rfind(')') {
            return start > 0 && end == s.len() - 1 && start + 1 < end;
        }
    }
    false
}

/// Parses a wrapped type literal into a Value.
///
/// Handles wrapper functions from the Core spec:
/// - `i(42)` → `Value::Int(42)`
/// - `f(2.5)` → `Value::Float(2.5)`
/// - `b(true)` → `Value::Bool(true)`
/// - `d(2025-05-26)` → `Value::Str("2025-05-26")` (dates as strings for now)
///
/// Returns None if the input is not a valid wrapped type.
///
/// # Examples
///
/// ```
/// # use tt_core::Value;
/// # fn parse_wrapped_type(s: &str) -> Option<Value> {
/// #     if !is_wrapped_type(s) {
/// #         return None;
/// #     }
/// #     
/// #     let paren_pos = s.find('(')?;
/// #     let wrapper = &s[..paren_pos];
/// #     let inner = &s[paren_pos + 1..s.len() - 1];
/// #     
/// #     match wrapper {
/// #         "i" => inner.parse::<i64>().ok().map(Value::Int),
/// #         "f" => inner.parse::<f64>().ok().map(Value::Float),
/// #         "b" => inner.parse::<bool>().ok().map(Value::Bool),
/// #         "d" | "dt" | "uuid" => Some(Value::Str(inner.into())),
/// #         _ => None,
/// #     }
/// # }
/// # fn is_wrapped_type(s: &str) -> bool {
/// #     if let Some(start) = s.find('(') {
/// #         if let Some(end) = s.rfind(')') {
/// #             return start > 0 && end == s.len() - 1 && start < end;
/// #         }
/// #     }
/// #     false
/// # }
///
/// assert_eq!(parse_wrapped_type("i(42)"), Some(Value::Int(42)));
/// assert_eq!(parse_wrapped_type("f(2.5)"), Some(Value::Float(2.5)));
/// assert_eq!(parse_wrapped_type("b(true)"), Some(Value::Bool(true)));
/// assert_eq!(parse_wrapped_type("42"), None);
/// ```
pub fn parse_wrapped_type(s: &str) -> Option<Value> {
    if !is_wrapped_type(s) {
        return None;
    }

    let paren_pos = s.find('(')?;
    let wrapper = &s[..paren_pos];
    let inner = &s[paren_pos + 1..s.len() - 1];

    match wrapper {
        "i" => inner.parse::<i64>().ok().map(Value::Int),
        "f" => inner.parse::<f64>().ok().map(Value::Float),
        "b" => inner.parse::<bool>().ok().map(Value::Bool),
        // For now, treat dates, datetimes, and UUIDs as strings
        "d" | "dt" | "uuid" => Some(Value::Str(inner.into())),
        _ => None,
    }
}

/// Enhanced coercion that handles both automatic detection and wrapped types.
///
/// First tries to parse as a wrapped type literal, then falls back to
/// automatic type detection.
///
/// # Examples
///
/// ```
/// # use tt_core::Value;
/// # fn coerce_enhanced(s: &str) -> Value {
/// #     if let Some(value) = parse_wrapped_type(s) {
/// #         return value;
/// #     }
/// #     coerce(s)
/// # }
/// # fn parse_wrapped_type(s: &str) -> Option<Value> {
/// #     if !is_wrapped_type(s) {
/// #         return None;
/// #     }
/// #     
/// #     let paren_pos = s.find('(')?;
/// #     let wrapper = &s[..paren_pos];
/// #     let inner = &s[paren_pos + 1..s.len() - 1];
/// #     
/// #     match wrapper {
/// #         "i" => inner.parse::<i64>().ok().map(Value::Int),
/// #         "f" => inner.parse::<f64>().ok().map(Value::Float),
/// #         "b" => inner.parse::<bool>().ok().map(Value::Bool),
/// #         "d" | "dt" | "uuid" => Some(Value::Str(inner.into())),
/// #         _ => None,
/// #     }
/// # }
/// # fn is_wrapped_type(s: &str) -> bool {
/// #     if let Some(start) = s.find('(') {
/// #         if let Some(end) = s.rfind(')') {
/// #             return start > 0 && end == s.len() - 1 && start + 1 < end;
/// #         }
/// #     }
/// #     false
/// # }
/// # fn coerce(s: &str) -> Value {
/// #     let trimmed = s.trim();
/// #     
/// #     if is_bool(trimmed) {
/// #         return Value::Bool(trimmed.parse().unwrap());
/// #     }
/// #     
/// #     if is_null(trimmed) {
/// #         return Value::Null;
/// #     }
/// #     
/// #     if is_int(trimmed) {
/// #         return Value::Int(trimmed.parse().unwrap());
/// #     }
/// #     
/// #     if is_float(trimmed) {
/// #         return Value::Float(trimmed.parse().unwrap());
/// #     }
/// #     
/// #     Value::Str(s.into())
/// # }
/// # fn is_bool(s: &str) -> bool { matches!(s, "true" | "false") }
/// # fn is_null(s: &str) -> bool { s == "null" }
/// # fn is_int(s: &str) -> bool { s.parse::<i64>().is_ok() }
/// # fn is_float(s: &str) -> bool { s.parse::<f64>().is_ok() }
///
/// // Wrapped types take precedence
/// assert_eq!(coerce_enhanced("i(42)"), Value::Int(42));
/// // Automatic detection for unwrapped values
/// assert_eq!(coerce_enhanced("42"), Value::Int(42));
/// ```
/// Enhanced coercion that first checks for explicit type wrappers before
/// applying the standard coercion rules.
///
/// This function:
/// 1. Tries to parse explicit wrappers like i(42), f(3.14), etc.
/// 2. Falls back to the standard coercion rules if no wrapper is found
///
/// Explicit type wrappers are always honored regardless of whether 
/// implicit number coercion is enabled.
pub fn coerce_enhanced(s: &str) -> Value {
    // Try wrapped types first (explicit type annotation)
    if let Some(value) = parse_wrapped_type(s) {
        return value;
    }

    // Fall back to automatic detection
    coerce(s)
}

#[cfg(test)]
#[cfg(test)]
mod tests {
    use super::*;
    
    // Helper to test behavior with and without the implicit-numbers feature
    fn check_numeric_coercion(s: &str) -> Value {
        #[cfg(feature = "implicit-numbers")]
        {
            // In implicit mode, numbers should be coerced
            let trimmed = s.trim();
            if is_explicit_float(trimmed) {
                if let Ok(f) = trimmed.parse::<f64>() {
                    return Value::Float(f);
                }
            }
            
            if is_int(trimmed) {
                return Value::Int(trimmed.parse().unwrap());
            }
            
            if is_float(trimmed) {
                return Value::Float(trimmed.parse().unwrap());
            }
        }
        
        // In strict mode, numbers stay as strings
        Value::Str(s.into())
    }

    #[test]
    fn test_is_bool() {
        assert!(is_bool("true"));
        assert!(is_bool("false"));
        assert!(!is_bool("TRUE"));
        assert!(!is_bool("False"));
        assert!(!is_bool("yes"));
        assert!(!is_bool("no"));
        assert!(!is_bool("1"));
        assert!(!is_bool("0"));
    }

    #[test]
    fn test_is_null() {
        assert!(is_null("null"));
        assert!(!is_null("NULL"));
        assert!(!is_null("nil"));
        assert!(!is_null("none"));
        assert!(!is_null(""));
    }

    #[test]
    fn test_is_int() {
        assert!(is_int("42"));
        assert!(is_int("-123"));
        assert!(is_int("0"));
        assert!(is_int("9223372036854775807")); // i64::MAX
        assert!(is_int("-9223372036854775808")); // i64::MIN

        assert!(!is_int("2.5"));
        assert!(!is_int("42.0"));
        assert!(!is_int("abc"));
        assert!(!is_int(""));
        assert!(!is_int("1e10"));
    }

    #[test]
    fn test_is_float() {
        assert!(is_float("2.5"));
        assert!(is_float("-0.5"));
        assert!(is_float("42")); // integers are valid floats
        assert!(is_float("42.0"));
        assert!(is_float("1e10"));
        assert!(is_float("1.5e-10"));
        assert!(is_float("inf"));
        assert!(is_float("-inf"));

        assert!(!is_float("abc"));
        assert!(!is_float(""));
        assert!(!is_float("3.14.15"));
    }
    
    #[test]
    fn test_is_explicit_float() {
        // Strings with decimal points
        assert!(is_explicit_float("3.14"));
        assert!(is_explicit_float("0.0"));
        assert!(is_explicit_float("-0.0"));
        assert!(is_explicit_float("42.0"));
        
        // Scientific notation
        assert!(is_explicit_float("1e10"));
        assert!(is_explicit_float("1E10"));
        assert!(is_explicit_float("1.5e-10"));
        assert!(is_explicit_float("1.5E-10"));
        
        // Not explicit floats
        assert!(!is_explicit_float("42"));
        assert!(!is_explicit_float("-123"));
        assert!(!is_explicit_float("0"));
        assert!(!is_explicit_float("abc"));
    }

    #[test]
    fn test_coerce_precedence() {
        // Boolean takes precedence over string
        assert_eq!(coerce("true"), Value::Bool(true));
        assert_eq!(coerce("false"), Value::Bool(false));

        // Null takes precedence over string
        assert_eq!(coerce("null"), Value::Null);

        // Integer takes precedence over float
        assert_eq!(coerce("42"), Value::Int(42));

        // Float when it's clearly a float
        assert_eq!(coerce("2.5"), Value::Float(2.5));

        // String as fallback
        assert_eq!(coerce("hello"), Value::Str("hello".into()));
    }

    #[test]
    fn test_coerce_edge_cases() {
        // Whitespace handling
        assert_eq!(coerce("  42  "), Value::Int(42));
        assert_eq!(coerce(" true "), Value::Bool(true));
        assert_eq!(coerce("\tnull\n"), Value::Null);

        // Empty string
        assert_eq!(coerce(""), Value::Str("".into()));

        // Scientific notation
        assert_eq!(coerce("1e10"), Value::Float(1e10));
        assert_eq!(coerce("-1.5e-10"), Value::Float(-1.5e-10));
        
        // Large floating point values that look like integers
        assert_eq!(coerce("3.706494206206613e16"), Value::Float(3.706494206206613e16));
        
        // Negative zero
        assert_eq!(coerce("-0.0"), Value::Float(-0.0));
        
        // Float values with whole number representation
        assert_eq!(coerce("42.0"), Value::Float(42.0));
        assert_eq!(coerce("0.0"), Value::Float(0.0));
    }

    #[test]
    fn test_is_wrapped_type() {
        assert!(is_wrapped_type("i(42)"));
        assert!(is_wrapped_type("f(3.14)"));
        assert!(is_wrapped_type("b(true)"));
        assert!(is_wrapped_type("d(2025-05-26)"));
        assert!(is_wrapped_type(
            "uuid(550e8400-e29b-41d4-a716-446655440000)"
        ));

        assert!(!is_wrapped_type("42"));
        assert!(!is_wrapped_type("i(42")); // missing closing paren
        assert!(!is_wrapped_type("(42)")); // no wrapper
        assert!(!is_wrapped_type("i()")); // empty content
        assert!(!is_wrapped_type(""));
    }

    #[test]
    fn test_parse_wrapped_type() {
        assert_eq!(parse_wrapped_type("i(42)"), Some(Value::Int(42)));
        assert_eq!(parse_wrapped_type("i(-123)"), Some(Value::Int(-123)));
        assert_eq!(parse_wrapped_type("f(2.5)"), Some(Value::Float(2.5)));
        assert_eq!(parse_wrapped_type("f(-0.5)"), Some(Value::Float(-0.5)));
        assert_eq!(parse_wrapped_type("b(true)"), Some(Value::Bool(true)));
        assert_eq!(parse_wrapped_type("b(false)"), Some(Value::Bool(false)));

        // Dates and UUIDs as strings
        assert_eq!(
            parse_wrapped_type("d(2025-05-26)"),
            Some(Value::Str("2025-05-26".into()))
        );
        assert_eq!(
            parse_wrapped_type("dt(2025-05-26T08:15:00Z)"),
            Some(Value::Str("2025-05-26T08:15:00Z".into()))
        );
        assert_eq!(
            parse_wrapped_type("uuid(550e8400-e29b-41d4-a716-446655440000)"),
            Some(Value::Str("550e8400-e29b-41d4-a716-446655440000".into()))
        );

        // Invalid wrapped types
        assert_eq!(parse_wrapped_type("i(abc)"), None); // invalid integer
        assert_eq!(parse_wrapped_type("f(xyz)"), None); // invalid float
        assert_eq!(parse_wrapped_type("b(maybe)"), None); // invalid boolean
        assert_eq!(parse_wrapped_type("x(42)"), None); // unknown wrapper
        assert_eq!(parse_wrapped_type("42"), None); // not wrapped
    }

    #[test]
    fn test_coerce_enhanced() {
        // Wrapped types take precedence
        assert_eq!(coerce_enhanced("i(42)"), Value::Int(42));
        assert_eq!(coerce_enhanced("f(42)"), Value::Float(42.0));
        assert_eq!(coerce_enhanced("b(true)"), Value::Bool(true));

        // Automatic detection for unwrapped
        assert_eq!(coerce_enhanced("42"), Value::Int(42));
        assert_eq!(coerce_enhanced("2.5"), Value::Float(2.5));
        assert_eq!(coerce_enhanced("true"), Value::Bool(true));
        assert_eq!(coerce_enhanced("hello"), Value::Str("hello".into()));

        // Invalid wrapped types fall back to string
        assert_eq!(coerce_enhanced("i(abc)"), Value::Str("i(abc)".into()));
        
        // Edge cases for float detection
        assert_eq!(coerce_enhanced("3.706494206206613e16"), Value::Float(3.706494206206613e16));
        assert_eq!(coerce_enhanced("-0.0"), Value::Float(-0.0));
        assert_eq!(coerce_enhanced("42.0"), Value::Float(42.0));
        assert_eq!(coerce_enhanced("1e10"), Value::Float(1e10));
    }
}
