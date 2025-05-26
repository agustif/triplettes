# Technical Debt Cleanup Tasks

## High Impact / Low Effort (Quick Wins)

### 1. Fix `bail!` Macro Issue
**Problem**: `bail!($err_type:ident)` expands to `Err($crate::Error::$err_type)` but most variants are nested (e.g., `InvalidTriple(..)`)
**Impact**: Using `bail!(EmptyObject)` silently fails to compile or gives wrong variant
**Fix**: Either drop that arm and force full paths, or make it wrap automatically:
```rust
$err_type:ident => Err($crate::Error::InvalidTriple($crate::InvalidTripleError::$err_type))
```

### 2. Remove Dead Code
**Problem**: `fast_split::split_triple` is `#[allow(dead_code)]` and ignores escapes
**Impact**: Confusing for maintainers; bloats compile time
**Fix**: Delete or gate behind feature flag (`raw-fast`)

### 3. Sentinel Error Code Cleanup  
**Problem**: Both scalar & SIMD splitters return bare `usize` codes (0/1/3)
**Impact**: Magic numbers leak into `parse_line`; harder to read and refactor
**Fix**: Replace with private enum:
```rust
enum PipeErr { None, One, Many }
```

### 4. Const "3" for "Too Many Pipes"
**Problem**: Hard-coded literal appears in ≥3 files
**Impact**: Risk of divergent values
**Fix**: Promote to `const TOO_MANY_PIPES: usize = 3;` in `parse::consts` module

## Medium Impact / Medium Effort

### 5. Whitespace Trimming Rules
**Problem**: `parse_line` only trims leading ASCII space (' '), not `\t` or Unicode spaces
**Impact**: Surprising round-trip behavior: "  user" (NBSP) won't round-trip like "  user"
**Fix**: Decide on ASCII-only (document it) or switch to `.trim_start()`/`.trim_matches(char::is_whitespace)`

### 6. Performance Micro-leak
**Problem**: Scalar splitter does `line.contains('\\')` (full scan) then iterates again if escapes exist
**Impact**: Double work on lines with escapes
**Fix**: Use `memchr(b'\\', ...)` instead of `contains`, which is vectorized

### 7. Value::Float Formatting
**Problem**: `f.fract() == 0.0` can be false for many "whole" floats due to precision (1e12 etc.)
**Impact**: May emit `f(100)` instead of `f(100.0)` unpredictably
**Fix**: Use `if f.trunc() == *f` instead

### 8. parse_line Function Size
**Problem**: 160+ LOC monolith
**Impact**: Harder to inline & maintain; MSRV 1.73 starts warning at 30 KB per fn
**Fix**: Extract "subject/predicate/object post-processing" into helpers

## Low Impact / Low Effort (Polish)

### 9. Documentation Issues
**Problem**: `unescape.rs` doc comment repeats identical paragraph twice
**Impact**: Noise in docs
**Fix**: Delete duplicate block

### 10. Redundant Bindings
**Problem**: `let object_raw = object_raw;` etc.
**Impact**: Clutter in hot path
**Fix**: Delete after debugging is done

### 11. `err!` Macro Shadowing
**Problem**: `err!(expr)` returns early but can look like `?`
**Impact**: Minor confusion when grepping for `?`
**Fix**: Rename to `bail_err!` or use `anyhow::bail!` when std is enabled

## Feature Gating Improvements

### 12. memchr Feature Gating
**Problem**: `fast_split` is compiled even when simd is off
**Impact**: Unused code in embedded/no-alloc builds
**Fix**: Put module behind `#[cfg(any(feature="fast", feature="simd"))]`

### 13. Triple Constructor const-ness
**Problem**: `pub const fn new(..)` is great, but most callers convert owned Strings
**Impact**: People may think they can use it in const-ctx with string literals
**Fix**: Clarify in docs or add `const fn from_strs(&'static str, &'static str, &'static str)`

## Test Infrastructure

### 14. Warning Hygiene
**Fix**: Add `#![deny(unused)]` at top of test/bench crates; leave main library at warn
**Pattern**:
```rust
#[cfg(feature = "implicit-numbers")]
pub fn is_int …           // only compiled when meaningful

#[cfg(any(test, feature = "implicit-numbers"))]
fn parse_number …          // unit-tests still have access
```

### 15. Benchmark Helper Cleanup
**Fix**: Add `#![allow(dead_code)]` in `benches/` files or move helpers to `bench::util` with `#[cfg(bench)]`

## Validation Issues Found

### 16. find_two_pipes Index Correction
**Problem**: Test expects `(4, 11)` but actual shows second pipe at different position
**Impact**: Might mask off-by-one error
**Fix**: Re-run tests with real input; ensure indices are correct

## Implementation Status

- ✅ **COMPLETED**: Parser core deduplication (P-1)
- ✅ **COMPLETED**: Fixed circular dependency causing SIGABRT
- ✅ **COMPLETED**: Fast-path wrapper detection optimization
- ✅ **COMPLETED**: Feature gating for numeric coercion functions
- ❌ **TODO**: All items listed above

## Priority Order

1. **Immediate** (blocking development): Items 1, 2, 3, 4
2. **Soon** (before next release): Items 5, 6, 7, 8
3. **When time permits**: Items 9-16

## Estimated Effort

- **Quick wins (1-4)**: ~2-3 hours total
- **Medium effort (5-8)**: ~1-2 days
- **Polish items (9-16)**: ~4-6 hours total

Total estimated cleanup time: **3-4 days**