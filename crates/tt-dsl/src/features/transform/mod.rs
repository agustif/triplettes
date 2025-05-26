//! Transformation modules for DSL features
//!
//! This module contains transformations that convert DSL sugar syntax
//! into standard Core triples, including:
//!
//! - Root-subject shorthand (`key | value` → `<root> | key | value`)
//! - Ditto tokens (`_` and `/` for repeated subject/predicate)
//! - Subject tuples (`path.[a b c]` expansion)
//! - Predicate tuples (`pred1 pred2 | val1 val2` expansion)
//! - Inline lists (`[item1, item2]` → indexed predicates)

// Modules
pub mod ditto_transform;
pub mod root_shorthand;

// Future modules
// pub mod tuple_transform;
// pub mod list_transform;

// Re-exports for internal use
// Note: These are used by the normalizer, so they're not actually unused
#[allow(unused_imports)]
pub(crate) use ditto_transform::{
    ditto_without_previous_error, try_transform_ditto_predicate, try_transform_ditto_subject,
};
#[allow(unused_imports)]
pub(crate) use root_shorthand::try_transform_shorthand;
