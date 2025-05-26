# Triplettes Macro Strategy

## Overview

This document outlines the macro strategy for the Triplettes project, explaining the types of macros implemented, their organization, and guidelines for using and extending them.

## Macro Philosophy

For v0.x, we follow these principles:

1. **Minimal and Focused**: Each macro serves a single, well-defined purpose
2. **Limited Scope**: Macros are kept small (≤20 LOC) and localized
3. **Explicit Behavior**: Avoid "magic" macros that hide control flow
4. **No-std Compatible**: Core macros maintain no_std compatibility
5. **Modular Organization**: Macros are organized by functionality

## Macro Types and Examples

### Error Handling Macros

Located in `crates/tt-core/src/macros/error_macros.rs`:

```rust
// Early return with an error
err!(Error::InvalidTriple);

// Early return with a specific error type
bail!(InvalidTriple);
```

### Triple Creation Macros

Located in `crates/tt-core/src/macros/triple_macros.rs`:

```rust
// Create a new Triple with less boilerplate
let t = triple!("user", "name", "Alice");
```

### String Manipulation Macros

Located in `crates/tt-dsl/src/macros/string_macros.rs`:

```rust
// Trim whitespace from a string
let trimmed = trim_ws!(input);

// Check if a string is empty or a comment
if is_empty_or_comment!(line) {
    // Skip processing...
}

// Canonicalize whitespace (trim and normalize internal spaces)
let canonical = canon_ws!("  too   many    spaces  ");
```

### Testing Macros

Located in `crates/tt-core/src/macros/test_macros.rs` and `crates/tt-dsl/tests/test_helpers.rs`:

```rust
// Assert parsing succeeds with expected components
assert_parse_ok!("user | name | Alice", "user", "name", "Alice");

// Assert parsing fails as expected
assert_parse_err!("invalid | missing_part");

// Assert DSL normalization works correctly
assert_norm_ok!(normalizer, "host | localhost", "app.settings", "host", "localhost");
```

## Directory Structure

```
crates/tt-core/src/macros/
├── mod.rs              # Main module file
├── error_macros.rs     # Error handling macros
├── triple_macros.rs    # Triple creation macros
└── test_macros.rs      # Testing helper macros

crates/tt-dsl/src/macros/
├── mod.rs              # Main module file
├── string_macros.rs    # String manipulation macros
└── test_macros.rs      # DSL-specific testing macros
```

## Integration Approach

Macros are integrated into each crate's module tree using `#[macro_use]`:

```rust
// In lib.rs
#[macro_use]
mod macros;
```

This makes the macros available throughout the crate without explicit imports, while keeping macro implementation details encapsulated.

## When to Use Macros

| Use macros for | Use regular functions for |
|----------------|---------------------------|
| Error handling patterns | Business logic |
| Testing boilerplate | Complex transformations |
| Small string operations | Anything with control flow |
| Triple creation shortcuts | Functionality that needs inspection |

## Guidelines for Future Macro Development

1. **Respect Current Organization**: Add new macros to the appropriate category file
2. **Keep It Simple**: Avoid complex macros that hide important behavior
3. **Document Well**: Include clear examples in doc comments
4. **Test Thoroughly**: Add doctests for all macros
5. **Avoid Nesting**: Prefer shallow composition over deep macro nesting
6. **Consider Scope**: Use macros only for repeated, mechanical patterns

## Future Considerations

As the project matures, we may introduce:

1. **Derive Macros**: For generating FromStr, QuickCheck, Serialize implementations
2. **Schema Macros**: For code generation from Triplettes schemas
3. **Attribute Macros**: For annotating struct fields with TTS metadata

These advanced macro types will be implemented in a dedicated `tt-macros` crate to keep core implementation clean and maintainable.

---

© Triplettes Project — Apache 2.0