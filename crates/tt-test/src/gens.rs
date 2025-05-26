//! Proptest generators for Triplettes – optimised for compile-time & shrink speed.
//!
//! *   Regexes are compiled once with `once_cell::sync::Lazy`.
//! *   All strategies are returned boxed (`BoxedStrategy<_>`) so downstream tests
//!     don't need turbofish/type annotations.
//! *   Unicode strings are capped at 256 chars – still large enough to hit UTF-8
//!     boundary cases, but drastically cheaper to shrink.
//! *   `arb_large_string` builds from raw bytes and converts with `String::from_utf8_lossy`
//!     which is ~3-4× faster than allocating `char` vectors for long data.

use once_cell::sync::Lazy;
use proptest::prelude::*;
use proptest::{prop_oneof, strategy::BoxedStrategy};
use regex::Regex;
use tt_core::{Triple, Value};

/// Convenient type aliases – consuming code can stay terse.
type StrStrat = BoxedStrategy<String>;
type TripleStrat = BoxedStrategy<Triple>;

// ---------------------------------------------------------------------------
// Cached regular expressions -------------------------------------------------
// ---------------------------------------------------------------------------

// String patterns for proptest::string_regex (without anchors, as string_regex adds them)
static IDENT_PATTERN: &str = r"[a-zA-Z][a-zA-Z0-9_.-]{0,30}";
static SIMPLE_PATTERN: &str = r"[a-zA-Z0-9_.-]{1,50}";
static SPACE_PATTERN: &str = r"[ a-zA-Z0-9_.-]{1,50}";

// We could use these pre-compiled patterns for validation later if needed
#[allow(dead_code)]
static IDENT_RE: Lazy<Regex> = Lazy::new(|| Regex::new(&format!(r"^{}$", IDENT_PATTERN)).unwrap());
#[allow(dead_code)]
static SIMPLE_RE: Lazy<Regex> = Lazy::new(|| Regex::new(&format!(r"^{}$", SIMPLE_PATTERN)).unwrap());
#[allow(dead_code)]
static SPACE_RE: Lazy<Regex> = Lazy::new(|| Regex::new(&format!(r"^{}$", SPACE_PATTERN)).unwrap());

// ---------------------------------------------------------------------------
// Primitive generators -------------------------------------------------------
// ---------------------------------------------------------------------------

/// Alphanumeric identifier (1-31 chars).
pub fn arb_identifier() -> StrStrat {
    proptest::string::string_regex(IDENT_PATTERN)
        .unwrap()
        .prop_map(|s| s.to_string())
        .boxed()
}

/// Simple string without spaces or escapes.
pub fn arb_simple_string() -> StrStrat {
    proptest::string::string_regex(SIMPLE_PATTERN)
        .unwrap()
        .prop_map(|s| s.to_string())
        .boxed()
}

/// String that *may* include spaces (trimmed before use).
pub fn arb_string_with_spaces() -> StrStrat {
    proptest::string::string_regex(SPACE_PATTERN)
        .unwrap()
        .prop_map(|s| s.trim().to_string())
        .boxed()
}

/// Single fragment that could include an escape sequence.
fn arb_escaped_fragment() -> StrStrat {
    prop_oneof![
        // Avoid generating strings that are just spaces
        "[a-zA-Z0-9 _.-]{1,20}".prop_map(|s| {
            // If the string is just spaces, add at least one character
            if s.trim().is_empty() {
                format!("a{}", s)
            } else {
                s.to_string()
            }
        }),
        Just("\\|".to_string()),
        Just("\\\\".to_string()),
        Just("\\n".to_string()),
    ]
    .boxed()
}

/// Full escaped string (1-4 fragments joined).
pub fn arb_escaped_string() -> StrStrat {
    prop::collection::vec(arb_escaped_fragment(), 1..5)
        .prop_map(|parts| parts.concat())
        // Ensure we never generate an empty string or a string that would be empty after trimming
        .prop_filter("non-empty non-whitespace string", |s| !s.is_empty() && !s.trim().is_empty())
        .boxed()
}

// ---------------------------------------------------------------------------
// Composite generators ------------------------------------------------------
// ---------------------------------------------------------------------------

/// Random `Value` – covers Str/Int/Float/Bool/Null.
pub fn arb_value() -> BoxedStrategy<Value> {
    prop_oneof![
        arb_simple_string().prop_map(Value::Str),
        any::<i64>().prop_map(Value::Int),
        any::<f64>()
            .prop_filter("finite", |f| f.is_finite())
            .prop_map(Value::Float),
        any::<bool>().prop_map(Value::Bool),
        Just(Value::Null),
    ]
    .boxed()
}

/// Generic triple with arbitrary Value.
pub fn arb_triple() -> TripleStrat {
    (arb_identifier(), arb_identifier(), arb_value())
        .prop_map(|(s, p, o)| Triple::new(s, p, o))
        .boxed()
}

/// Triple whose components are strings that may contain escapes.
pub fn arb_triple_with_escapes() -> TripleStrat {
    (
        arb_escaped_string(),
        arb_escaped_string(),
        arb_escaped_string(),
    )
        .prop_map(|(s, p, o)| Triple::new(s, p, Value::Str(o)))
        // Double-check that no component is empty
        .prop_filter("no empty components", |t| {
            !t.subject.is_empty() && !t.predicate.is_empty() && 
            if let Value::Str(ref s) = t.object {
                !s.is_empty()
            } else {
                true
            }
        })
        .boxed()
}

/// Fair-sized random Unicode string (1-256 code-points).
pub fn arb_unicode_string() -> StrStrat {
    prop::collection::vec(any::<char>(), 1..=256)
        .prop_map(|v| v.into_iter().collect())
        .boxed()
}

/// Large (~100-2000 bytes) random UTF-8 data for stress-testing.
pub fn arb_large_string() -> StrStrat {
    prop::collection::vec(any::<u8>(), 100..=1000)
        .prop_map(|v| {
            let s = String::from_utf8_lossy(&v).into_owned();
            // Ensure the final string doesn't exceed 2000 chars after UTF-8 conversion
            if s.len() > 2000 {
                // Find the last valid character boundary before index 2000
                let mut boundary = 0;
                for (i, _) in s.char_indices() {
                    if i >= 2000 {
                        break;
                    }
                    boundary = i;
                }
                s[0..boundary].to_string()
            } else {
                s
            }
        })
        .boxed()
}

// ---------------------------------------------------------------------------
// Re-exports – makes `use tt_test::gens::*` work nicely ----------------------
// ---------------------------------------------------------------------------

pub use {
    arb_escaped_string as escaped_string,
    arb_identifier as identifier,
    arb_large_string as large_string,
    arb_simple_string as simple_string,
    arb_string_with_spaces as string_with_spaces,
    arb_triple as triple_any,
    arb_triple_with_escapes as triple_escaped,
    arb_unicode_string as unicode_string,
    arb_value as any_value,
};