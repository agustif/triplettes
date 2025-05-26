# Triplettes Fuzzing

This directory contains fuzzing infrastructure for the Triplettes project, focusing on finding edge cases in parsing and serialization.

## Setup

To get started with fuzzing:

```bash
# Install cargo-fuzz if you don't have it
cargo install cargo-fuzz

# Run a fuzzing target
cargo fuzz run roundtrip
```

## Fuzzing Targets

We have several fuzzing targets to test different aspects of the codebase:

- **roundtrip**: Tests parsing and serialization roundtrip - verifies that `parse_line(to_string(parse_line(input)))` produces identical results
- **parse_only**: Tests just the parsing function to find crashes or panics
- **mixed_unicode**: Ensures Unicode characters are handled correctly in all components

## Running Locally

```bash
# Basic run (Ctrl+C to stop)
cargo fuzz run roundtrip

# Limited run (100,000 iterations or 5 minutes)
cargo fuzz run roundtrip -- -runs=100000 -max_total_time=300

# Run with more detailed output
cargo fuzz run roundtrip -- -v
```

## Seed Corpus and Dictionary

- The `corpus/roundtrip/` directory contains seed inputs to give the fuzzer a good starting point
- `dictionary.txt` contains tokens that help the fuzzer generate valid-looking inputs

## CI Integration

We run fuzzing in CI:
- On PRs that touch core or fuzzing code (short runs)
- Nightly extended runs (1 hour+)

Crashes are automatically uploaded as artifacts.

## Handling Crashes

When the fuzzer finds a crash:

1. The input is saved to `fuzz/artifacts/roundtrip/<crash-id>`
2. Reproduce it locally: `cargo fuzz run roundtrip fuzz/artifacts/roundtrip/<crash-id>`
3. Add a regression test to `tt-core/tests/regression_*.rs`
4. Fix the code
5. Commit both the fix and the crashing input as a corpus addition

## Adding New Fuzzing Targets

To add a new target:

1. Create a new file in `fuzz/fuzz_targets/your_target.rs`
2. Add it to `Cargo.toml` in the fuzz directory
3. Create a seed corpus in `corpus/your_target/`

## Why Fuzzing Matters

Fuzzing complements our property testing by:
- Finding edge cases in parsers that property tests might miss
- Discovering potential security issues (panics, crashes)
- Ensuring robustness with unexpected inputs

Happy fuzzing!