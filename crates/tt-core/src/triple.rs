use crate::Value;
use alloc::string::String;

/// Core triple: subject | predicate | object
#[derive(Debug, Clone, PartialEq)]
pub struct Triple {
    pub subject: String,
    pub predicate: String,
    pub object: Value,
}

impl Triple {
    /// Create a new triple
    pub const fn new(subject: String, predicate: String, object: Value) -> Self {
        Self {
            subject,
            predicate,
            object,
        }
    }
}
