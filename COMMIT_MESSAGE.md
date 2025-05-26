# fix(tt-core): implement strict type coercion and preserve control characters

## Issues Addressed
1. Fuzzing discovered that control characters like `\r` and `\0` were being lost during 
   serialization/parsing roundtrips, affecting data fidelity.
2. Type coercion was automatically converting numeric-like strings to integers/floats,
   which wasn't fully spec-compliant and broke roundtrip consistency.
3. Edge cases in test generators produced invalid empty components.

## Root Causes
- The `parse_line` function was using `trim()` instead of `trim_matches(' ')`,
  which incorrectly removed control characters.
- Type coercion was overly aggressive, converting any string that looked like a number.
- Test generators could produce edge cases not handled by the parser.

## Fixes
1. **Control Character Preservation**:
   - Modified `parse_line` to use `trim_matches(' ')` to preserve control characters
   - Added handling for whitespace-only objects, preserving them as single spaces

2. **Spec-Compliant Type Coercion**:
   - Made type coercion strict by default (only explicit wrappers and true/false/null)
   - Added an opt-in `implicit-numbers` feature flag for YAML-like automatic coercion
   - Updated serialization to consistently handle special float values

3. **Generator Improvements**:
   - Fixed generators to never produce empty components
   - Added proper handling of UTF-8 boundaries in large string generator
   - Added tests to verify roundtrip fidelity

## Spec Updates
- Updated SPEC.md to explicitly document type coercion behavior
- Added guidance about preserving strings vs automatic coercion

## Implementation Details
- Made strict parsing the default for perfect round-trip fidelity
- Added comprehensive test cases for all edge cases
- Fixed test failures by properly handling space trimming and UTF-8 boundaries

All tests now pass and the implementation is fully spec-compliant with lossless roundtripping.