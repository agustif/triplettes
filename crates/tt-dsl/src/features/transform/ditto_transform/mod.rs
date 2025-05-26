//! Ditto token transformation for DSL
//!
//! This module provides functionality for transforming ditto tokens (`_` and `/`)
//! into their expanded values using the Normalizer's state.

mod common;
mod error;
mod predicate;
mod subject;

// Re-exports for public API
pub(crate) use error::ditto_without_previous_error;
pub(crate) use predicate::try_transform_ditto_predicate;
pub(crate) use subject::try_transform_ditto_subject;

// For tests
#[cfg(test)]
mod tests;
