//! Triplettes DSL normalizer - converts author-mode sugar to stateless Core
//!
//! The DSL layer provides convenient author-mode syntax that gets normalized
//! to stateless Core triples:
//!
//! - Root-subject shorthand: `key | value` → `<root> | key | value`
//! - Ditto tokens: `_` for repeated subject, `/` for repeated predicate
//! - Subject tuples: `user.[a b c] | role | admin` → multiple triples
//! - Predicate tuples: `user | id name | u1 Alice` → multiple triples
//! - Inline lists: `user | tags | [a, b, c]` → multiple indexed triples

#![no_std]

extern crate alloc;

// Re-export core types
pub use tt_core::{Error, Result, Triple, Value};

// Public exports
pub use normalizer::Normalizer;

// Public exports from features
pub use features::config::root_config::RootConfig;

// Macros first to make them available throughout the crate
#[macro_use]
mod macros;

// Macros are automatically exported to crate root via #[macro_export]
// No need to re-export them here

// Internal modules
mod ditto;
mod features;
mod lists;
mod normalizer;
mod tuples;
