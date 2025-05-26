//! Macros for the tt-dsl crate
//!
//! This module contains utility macros designed to simplify common patterns
//! in the DSL normalization code. Each macro follows simple patterns and
//! avoids complex control flow or magic behaviors.
//!
//! Categories of macros:
//! - String manipulation - Helpers for common string operations
//! - Testing helpers - Simplify DSL normalization tests

mod string_macros;
mod test_macros;

// No additional re-exports needed as the macros are already
// tagged with #[macro_export] for crate-level visibility
