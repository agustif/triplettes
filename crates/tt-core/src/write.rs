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
    
    // Handle object value with special consideration for floats
    let escaped_object = match &triple.object {
        Value::Str(s) => escape(s),
        Value::Float(f) => {
            // Ensure float representation preserves type information
            if f.fract() == 0.0 && f.is_finite() {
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
            }
        },
        _ => triple.object.to_string(), // Other values don't need special handling
    };
    
    alloc::format!(
        "{} | {} | {}",
        escaped_subject,
        escaped_predicate,
        escaped_object
    )
}
