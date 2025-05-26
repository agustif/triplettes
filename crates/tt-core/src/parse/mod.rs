// Parse module for Triplettes Core
//
// This module provides functionality for parsing Triplettes lines into Triple objects.

pub mod unescape;
mod fast_split;
#[cfg(feature = "simd")]
mod simd_split;
mod parse_line;

// Main parser implementation - uses simd_split utilities
pub use parse_line::parse_line;

// Internal utilities for other modules
pub(crate) use fast_split::find_two_pipes;
#[cfg(feature = "simd")]
pub(crate) use simd_split::extract_triple_parts;