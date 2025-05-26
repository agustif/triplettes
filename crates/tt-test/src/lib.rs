//! Testing utilities for the Triplettes project.
//!
//! This crate provides utilities for testing Triplettes components, including
//! property testing generators and helper functions.

/// Property test generators for Triplettes types.
pub mod gens;

/// Simple test helpers for basic functionality checks.
pub mod helpers {
    use tt_core::{parse_line, to_string, Triple, Value};

    /// Create a simple test triple for verification.
    pub fn create_test_triple() -> Triple {
        Triple::new(
            "test_subject".to_string(),
            "test_predicate".to_string(),
            Value::Str("test_object".to_string()),
        )
    }

    /// Test that parsing and serialization work correctly.
    /// 
    /// This is a simple deterministic test that can be used to verify
    /// that the core functionality is working properly.
    pub fn verify_roundtrip() -> bool {
        let triple = create_test_triple();
        let serialized = to_string(&triple);
        
        match parse_line(&serialized) {
            Ok(parsed) => parsed == triple,
            Err(_) => false,
        }
    }
    
    /// Get a pre-defined set of test triples.
    pub fn get_test_triples() -> Vec<Triple> {
        vec![
            Triple::new("user".to_string(), "name".to_string(), Value::Str("Alice".to_string())),
            Triple::new("user".to_string(), "age".to_string(), Value::Int(30)),
            Triple::new("user".to_string(), "active".to_string(), Value::Bool(true)),
            Triple::new("user".to_string(), "data".to_string(), Value::Null),
        ]
    }
}

// Re-export common testing utilities for easy access
pub use gens::*;
pub use helpers::*;