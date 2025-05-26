# Triplettes Project Backlog

This document tracks planned enhancements, optimizations, and features for the Triplettes project.

## Performance Optimizations

### Regex Engine Replacement

Replace standard `regex` with `regex-automata` for better performance:

- **Crate**: [regex-automata](https://crates.io/crates/regex-automata) v0.4+
- **Benefits**: 
  - Fully deterministic DFA path for higher throughput on large inputs
  - Better performance for streaming parsers (e.g., RawTripleStream)
  - Efficient for many-pattern searching

#### Implementation Notes:

```rust
// Cargo.toml
[dependencies]
regex-automata = "0.4"

// Code changes
use regex_automata::{dfa::Automaton, Regex};

static EMAIL_RE: Regex = Regex::new(r"(?i)[a-z0-9._%+-]+@[a-z0-9.-]+\.[a-z]{2,}").unwrap();

let count = EMAIL_RE
    .find_iter(bytes)        // works on &[u8] for zero-copy
    .count();
```

#### When to use alternatives:
- For simple substring search (no captures/character classes): `aho-corasick`
- For single-char patterns or delimiter searches: `memchr` / `bstr` utilities
- For finding a small set of literals: `aho_corasick::AhoCorasick::new(patterns)`

### Other Performance Items

- Implement streaming parser proof-of-concept
- Add memory footprint benchmarks
- Polish SIMD implementation with proper feature gates

## Testing Infrastructure

- Create CI benchmark workflow
- Implement `StreamError` enum for better error handling
- Refactor ring buffer implementation
- Set `PROPTEST_CASES=256` in CI
- Store Criterion reports as artifacts

## Documentation

- Complete EBNF grammar documentation
- Add examples for common use cases
- Create API documentation with examples