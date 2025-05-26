use crate::Triple;
use alloc::string::String;

/// Convert a Triple back to canonical string format
/// Format: "subject | predicate | object"
pub fn to_string(triple: &Triple) -> String {
    alloc::format!(
        "{} | {} | {}",
        triple.subject,
        triple.predicate,
        triple.object
    )
}
