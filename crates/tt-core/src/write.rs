use crate::{Triple, Value};
use alloc::string::String;

// Import the escape function from the unescape module
use crate::parse::unescape::escape;

/// Convert a Triple back to canonical string format
/// Format: "subject | predicate | object"
///
/// This function properly escapes special characters in subject, predicate,
/// and string object values, such as:
/// - Pipe characters `|` become `\|`
/// - Backslashes `\` become `\\`
/// - Newlines become `\n`
/// 
/// All other characters, including control characters, are preserved as-is
/// according to the Triplettes specification.
pub fn to_string(triple: &Triple) -> String {
    // Escape special characters in subject and predicate
    let escaped_subject = escape(&triple.subject);
    let escaped_predicate = escape(&triple.predicate);
    
    // Handle object value with special consideration for different types
    let escaped_object = match &triple.object {
        Value::Str(s) => escape(s),
        Value::Int(i) => {
            // Add explicit integer wrapper
            alloc::format!("i({})", i)
        },
        Value::Float(f) => {
            // Add explicit float wrapper with proper formatting
            let float_str = if f.fract() == 0.0 && f.is_finite() {
                // For whole numbers, add .0 to ensure it's recognized as a float
                // For -0.0, this preserves the negative sign: -0.0
                alloc::format!("{}.0", f)
            } else if f.is_nan() {
                // Handle NaN consistently
                "NaN".to_string()
            } else if f.is_infinite() && *f > 0.0 {
                // Handle positive infinity
                "Infinity".to_string()
            } else if f.is_infinite() {
                // Handle negative infinity
                "-Infinity".to_string()
            } else {
                // Regular float formatting for non-whole numbers
                f.to_string()
            };
            alloc::format!("f({})", float_str)
        },
        Value::Bool(b) => b.to_string(), // booleans are auto-coerced
        Value::Null => "null".to_string(), // null is auto-coerced
    };
    
    alloc::format!(
        "{} | {} | {}",
        escaped_subject,
        escaped_predicate,
        escaped_object
    )
}
