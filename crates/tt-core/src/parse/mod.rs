// Parse module for Triplettes Core
//
// This module provides functionality for parsing Triplettes lines into Triple objects.

pub mod unescape;
mod fast_split;
#[cfg(feature = "simd")]
mod simd_split;
mod parse_line;

// Main parser implementation - uses extract_triple_parts
pub use parse_line::parse_line;

// Internal utilities for other modules
pub(crate) use fast_split::find_two_pipes;

// Export triple extraction utility
// When SIMD is enabled, use the SIMD-accelerated version
// Otherwise, provide a scalar fallback
#[cfg(feature = "simd")]
pub(crate) use simd_split::extract_triple_parts;

// Fallback scalar implementation is now handled internally in parse_line.rs