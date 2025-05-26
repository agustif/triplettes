//! Macros for the tt-core crate
//!
//! This module contains small, focused utility macros that reduce boilerplate
//! and improve code readability throughout the codebase. Each macro is kept
//! simple and follows clear patterns similar to Rust standard library macros.
//!
//! Categories of macros:
//! - Error handling - Simplify common error return patterns
//! - Triple creation - Shortcuts for creating Triple objects
//! - Test helpers - Assertion macros for testing parse functionality

mod error_macros;
mod test_macros;
mod triple_macros;

// No additional re-exports needed as the macros are already
// tagged with #[macro_export] for crate-level visibility
