# Triplettes Core Specification Clarifications

**Version**: 1.0-clarified  
**Date**: 2025-01-27  
**Status**: DRAFT - Addressing Implementation vs. Specification Discrepancies

## Overview

This document addresses critical discrepancies discovered between the Triplettes Core specification and the actual implementation behavior. These clarifications are essential for ensuring consistent behavior across implementations and preventing subtle bugs in parsing and serialization.

## Critical Discrepancies Found

### 1. Whitespace Handling Inconsistency

**Issue**: The specification is ambiguous about whitespace trimming behavior in object fields.

**Stated Behavior** (SPEC.md §3):
> "One optional ASCII space on each side is canonical but not required when parsing"

**Actual Implementation Behavior**:
- **Subjects & Predicates**: Leading AND trailing spaces are trimmed (`trim_matches(' ')`)
- **Objects**: Leading spaces are trimmed, trailing spaces are preserved (`trim_start_matches(' ')`)
- **Whitespace-only objects**: Collapsed to a single space `" "`

**Impact**: 
- Round-trip tests fail for strings like `"a "` → `"a"` 
- Property tests expect symmetric trimming but get asymmetric behavior

**Resolution**: 
```
CLARIFIED BEHAVIOR:
- Subject/Predicate: Trim leading and trailing ASCII spaces
- Object: Trim ONLY leading ASCII spaces (preserve trailing for round-trip fidelity)
- Whitespace-only object: Normalize to single space " "
```

### 2. Type Coercion Feature Flag Confusion

**Issue**: The relationship between `implicit-numbers` feature and default behavior is unclear.

**Stated Behavior** (SPEC.md §4.1):
> "By default, Triplettes Core follows strict type coercion rules"

**Actual Implementation Issues**:
- Tests assume numeric coercion is always available
- Feature-gated functions (`is_int`, `is_float`) are used in tests regardless of feature state
- Default behavior testing is inconsistent

**Impact**:
- Compilation failures when `implicit-numbers` is disabled
- Unclear which coercion rules apply in which contexts

**Resolution**:
```
CLARIFIED BEHAVIOR:
- DEFAULT (strict mode): Only boolean and null coercion
- WITH implicit-numbers: Numeric string coercion enabled
- Tests MUST be feature-aware and test both modes
```

### 3. Escape Sequence Preservation vs. Error Handling

**Issue**: Unknown escape sequences have inconsistent handling expectations.

**Stated Behavior** (SPEC.md §3.2):
> "Parser performs only these three replacements: \\, \|, \n"

**Implementation Reality**:
- Unknown escapes like `\x`, `\t` are PRESERVED as `\x`, `\t`
- Only trailing backslash `\` causes parse error
- This preserves Windows paths like `C:\Program Files`

**Test Expectation Conflicts**:
- Some tests expect unknown escapes to cause errors
- Other tests expect preservation behavior

**Resolution**:
```
CLARIFIED BEHAVIOR:
- Known escapes (\\, \|, \n): Process as specified
- Unknown escapes (\x, \t, etc.): PRESERVE literal backslash + character
- Trailing backslash: ERROR (incomplete escape)
- Rationale: Windows path compatibility
```

### 4. Floating Point Special Cases

**Issue**: Special float values (-0.0, NaN, Infinity) have undefined round-trip behavior.

**Discovered Issues**:
- Test expects `-0.0` → `Int(0)` coercion (incorrect)
- Actual behavior: `-0.0` → `f(-0.0)` → `Float(-0.0)` (correct)
- NaN/Infinity serialization works but lacks test coverage

**Resolution**:
```
CLARIFIED BEHAVIOR:
- -0.0: Preserves as Float(-0.0) through round-trip
- NaN: Serializes as f(NaN), parses back as Float(NaN)
- ±Infinity: Serializes as f(Infinity)/f(-Infinity)
- Whole floats: Serialized with .0 suffix for clarity
```

### 5. Empty Component Handling

**Issue**: Inconsistent behavior for empty subject/predicate/object fields.

**Current Behavior**:
- Empty subject: ERROR (`EmptySubject`)
- Empty predicate: ERROR (`EmptyPredicate`)  
- Empty object (no chars): ERROR (`EmptyObject`)
- Whitespace-only object: Normalized to `" "`

**Edge Cases**:
- `"| |"` → Empty subject error
- `"a| |b"` → Empty predicate error
- `"a|b|"` → Empty object error
- `"a|b| "` → Object becomes `" "`

**Resolution**:
```
CLARIFIED BEHAVIOR:
- Empty components (subject/predicate/object): Always ERROR
- Whitespace-only components:
  * Subject/Predicate: ERROR (trimmed to empty)
  * Object: Normalized to single space " "
```

## Additional Potential Discrepancies

### 6. Unicode Handling

**Potential Issue**: Specification mentions "UTF-8" but implementation may have edge cases.

**Areas to Verify**:
- Unicode normalization behavior
- Emoji and symbol handling
- Bidirectional text considerations
- Multi-byte character boundary handling in pipe detection

### 7. Control Character Preservation

**Current Behavior**: Most control characters are preserved as-is.

**Unclear Cases**:
- `\r` (carriage return): Preserved
- `\t` (tab): Preserved (not escaped)
- `\0` (null byte): Preserved
- Other control chars (0x01-0x1F): Preserved

**Need Clarification**: Should tabs/null bytes be escaped for safety?

### 8. Line Ending Handling

**Potential Issue**: How are different line endings handled?

**Areas to Verify**:
- `\n` (LF): Properly escaped
- `\r\n` (CRLF): Treatment unclear
- `\r` (CR): Treatment unclear
- Mixed line endings in input streams

### 9. Memory and Performance Guarantees

**Unstated Behaviors**:
- Maximum line length handling
- Memory allocation patterns during parsing
- Performance characteristics for deeply nested escapes
- Stack safety for very long input lines

### 10. Error Message Consistency

**Current Issues**:
- Error types are well-defined
- Error messages may vary between implementations
- Error position reporting is inconsistent

## Recommended Specification Updates

### Section 3.1 - Field Grammar (Revised)

```
Object field processing:
1. Split on unescaped pipe characters
2. For each component:
   - Subject/Predicate: trim_matches(' ') → ERROR if empty
   - Object: trim_start_matches(' ') → normalize whitespace-only to " "
3. Apply escape sequence processing
4. Apply type coercion (feature-dependent)
```

### Section 3.2 - Escaping (Clarified)

```
Standard escapes (MUST process):
- \\ → \ (literal backslash)
- \| → | (literal pipe)  
- \n → LF (newline)

Unknown escapes (MUST preserve):
- \x → \x (literal backslash + x)
- \t → \t (literal backslash + t)
- Any \<char> not in standard set

Invalid escapes (MUST error):
- \ at end of input (trailing backslash)
```

### Section 4.1 - Type Coercion (Clarified)

```
Default (strict) mode:
- true/false → Bool(true/false)
- null → Null
- All other strings → Str(unchanged)

With implicit-numbers feature:
- Additional numeric coercion applies
- Integer-like strings → Int
- Float-like strings → Float
- Boolean/null coercion still applies
```

## Implementation Checklist

- [ ] Update all tests to match clarified behaviors
- [ ] Add feature-aware test coverage
- [ ] Document whitespace handling in API docs
- [ ] Add comprehensive escape sequence tests
- [ ] Test Unicode edge cases
- [ ] Verify floating-point special cases
- [ ] Add round-trip fidelity tests
- [ ] Document performance characteristics
- [ ] Standardize error messages
- [ ] Add compatibility test suite

## Breaking Changes Required

1. **Test Updates**: Multiple tests need fixes to match actual behavior
2. **Documentation**: API docs must reflect actual trimming behavior
3. **Error Handling**: Clarify which escape patterns are errors vs. preserved
4. **Feature Flags**: Ensure consistent behavior with/without `implicit-numbers`

## Compatibility Notes

These clarifications should NOT break existing correct usage, but they will:
- Fix tests that had incorrect expectations
- Clarify edge case behaviors
- Ensure consistent behavior across implementations
- Prevent subtle round-trip data corruption

---

**Next Steps**: 
1. Review and approve these clarifications
2. Update the main specification document
3. Fix all affected tests and documentation
4. Add comprehensive test coverage for edge cases
5. Consider adding a compatibility test suite for cross-implementation verification