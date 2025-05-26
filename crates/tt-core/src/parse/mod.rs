// Parse module for Triplettes Core
//
// This module provides functionality for parsing Triplettes lines into Triple objects.

#[allow(clippy::module_inception)]
mod parse;
pub mod unescape;
mod simd_split;

pub use parse::parse_line;

// Re-export internal functions for use within the crate
pub(crate) use simd_split::extract_triple_parts;
