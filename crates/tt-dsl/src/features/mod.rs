//! Feature modules for DSL normalization
//!
//! This module contains the various feature transformations that
//! the Normalizer applies to convert DSL syntax to Core triples.

// Config features
pub mod config;

// Transform features
pub mod transform;

// Re-exports for internal use
pub(crate) use config::root_config::RootConfig;
pub(crate) use transform::root_shorthand::try_transform_shorthand;
// Ditto transformation functions
pub(crate) use transform::ditto_transform::{
    try_transform_ditto_predicate, try_transform_ditto_subject,
};
