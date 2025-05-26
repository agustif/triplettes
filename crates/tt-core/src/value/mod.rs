//! Value module for Triplettes Core
//!
//! This module provides the Value enum and related functionality including
//! type coercion and parsing.

mod coerce;
#[allow(clippy::module_inception)]
mod value;

pub use coerce::{coerce, coerce_enhanced};
pub use value::Value;
