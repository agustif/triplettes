# Binary Size Tracking & Optimization Guide

> **Goal**: Keep `tt-core` tiny and `tt-cli` under 500KB while maintaining functionality  
> **Target**: <100KB core library, <500KB CLI binary (stripped, musl)  
> **Strategy**: Continuous measurement, regression detection, optimization passes

## Overview

Binary size directly impacts:
- **Distribution speed**: Faster downloads, smaller Docker images
- **Startup time**: Less code to load = faster cold starts
- **Memory footprint**: Important for embedded/constrained environments
- **WASM viability**: Browser and edge computing deployment

## Measurement Strategy

### 1. Size Check Example Binary

Create a minimal binary that exercises the full public API:

```rust
// examples/size_check.rs
#![no_main]
#![no_std]

extern crate alloc;
use alloc::string::String;

#[no_mangle]
extern "C" fn main() {
    // Force inclusion of entire public API
    let _ = tt_core::parse_line("s | p | o");
    let triple = tt_core::triple!("subject", "predicate", "object");
    let _ = tt_core::to_string(&triple);
    let _ = tt_core::coerce("42");
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
```

### 2. CI Measurement Workflow

```yaml
# .github/workflows/binary-size.yml
name: Binary Size Tracking

on: [push, pull_request]

jobs:
  size-check:
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v4
    
    - name: Install Rust toolchain
      uses: dtolnay/rust-toolchain@stable
      with:
        targets: x86_64-unknown-linux-musl
        components: llvm-tools-preview
    
    - name: Install tools
      run: |
        cargo install cargo-binutils cargo-bloat cargo-llvm-lines
    
    - name: Build size check binary
      run: |
        cargo build --release --example size_check \
          --target x86_64-unknown-linux-musl \
          --no-default-features
        strip target/x86_64-unknown-linux-musl/release/examples/size_check
    
    - name: Measure size
      id: size
      run: |
        SIZE=$(stat -c%s target/x86_64-unknown-linux-musl/release/examples/size_check)
        echo "bytes=$SIZE" >> $GITHUB_OUTPUT
        echo "Binary size: $SIZE bytes"
    
    - name: Size regression check
      run: |
        LIMIT=102400  # 100KB hard limit for core
        if [ "${{ steps.size.outputs.bytes }}" -gt $LIMIT ]; then
          echo "::error::Binary size ${{ steps.size.outputs.bytes }} exceeds limit $LIMIT"
          exit 1
        fi
    
    - name: Section analysis
      run: |
        cargo size --release --example size_check \
          --target x86_64-unknown-linux-musl -- -A
    
    - name: Symbol bloat analysis
      run: |
        cargo bloat --release --example size_check \
          --target x86_64-unknown-linux-musl -n 20
    
    - name: LLVM IR analysis
      run: |
        cargo llvm-lines --package tt-core
```

### 3. Baseline Tracking

Store size baselines in version control:

```toml
# ci/size-baselines.toml
[targets]
"x86_64-unknown-linux-musl" = { core = 98304, cli = 491520 }  # bytes
"aarch64-apple-darwin" = { core = 102400, cli = 512000 }
"x86_64-pc-windows-msvc" = { core = 106496, cli = 524288 }

[thresholds]
core_growth_percent = 5.0    # Fail if core grows >5%
cli_growth_percent = 3.0     # Fail if CLI grows >3%
absolute_limits = { core = 131072, cli = 524288 }  # Hard caps
```

## Size Analysis Tools

### 1. Section Breakdown

```bash
# View size by section
cargo size --release --target x86_64-unknown-linux-musl -A

# Example output:
# section         size      addr
# .text          45234   0x401000
# .rodata        12456   0x410000  
# .data            512   0x413000
# .bss            1024   0x413200
```

### 2. Symbol-Level Analysis

```bash
# Top 20 largest symbols
cargo bloat --release -n 20 --filter tt_core

# Example output showing potential optimization targets:
# File  .text     Size Crate
# 12.3%  5.5KB    std::fmt::float::float_to_decimal_common_exact
#  8.1%  3.6KB    regex::exec::ExecNoSync::find_at
#  4.2%  1.9KB    core::str::pattern::TwoWaySearcher::new
```

### 3. Generic Instantiation Analysis

```bash
# Check for generic bloat
cargo llvm-lines --package tt-core

# Example output:
# Lines        Copies Function name
# -----        ------ -------------
#   234 (18%)     12 core::fmt::Formatter::pad_integral
#   156 (12%)      8 alloc::vec::Vec<T>::extend_from_slice
#    89 (7%)       4 serde::de::Visitor::visit_str
```

## Optimization Techniques

### 1. Profile-Guided Optimization

```toml
# Cargo.toml
[profile.release]
lto = "fat"                    # Link-time optimization
codegen-units = 1              # Single codegen unit
opt-level = "z"                # Optimize for size
panic = "abort"                # Remove unwinding code
strip = "symbols"              # Strip debug symbols
```

### 2. Feature Minimization

```toml
# Core crate with minimal features
[package]
name = "tt-core"

[features]
default = []
std = ["dep:std"]              # Only enable std when needed
serde = ["dep:serde"]          # Optional serialization
crc = ["dep:crc32fast"]        # Optional integrity checking

[dependencies]
serde = { version = "1.0", optional = true, default-features = false }
crc32fast = { version = "1.3", optional = true }
```

### 3. Dynamic vs Static Dispatch

```rust
// Prefer static dispatch for core functionality
pub trait Parser {
    fn parse(&self, input: &str) -> Result<Triple>;
}

// Instead of Box<dyn Parser>, use generics:
pub fn parse_with<P: Parser>(parser: P, input: &str) -> Result<Triple> {
    parser.parse(input)
}
```

### 4. String Optimization

```rust
// Use Cow<str> to avoid unnecessary allocations
use std::borrow::Cow;

pub fn normalize_field(input: &str) -> Cow<str> {
    if needs_normalization(input) {
        Cow::Owned(normalize_string(input))
    } else {
        Cow::Borrowed(input)
    }
}

// Use compact string representations
#[derive(Debug, Clone)]
pub struct CompactTriple {
    // Use u32 offsets into a shared string pool instead of String
    subject_offset: u32,
    predicate_offset: u32,
    object_offset: u32,
    pool: Rc<str>,
}
```

### 5. Dependency Minimization

```rust
// Replace heavy dependencies with lighter alternatives
// Instead of: regex = "1.0"
// Use: memchr = "2.5" for simple pattern matching

use memchr::memchr;

pub fn find_pipe(input: &[u8]) -> Option<usize> {
    memchr(b'|', input)  // Much smaller than regex
}
```

## Size Regression Prevention

### 1. PR Size Checks

```bash
# Local development script
#!/bin/bash
# scripts/check-size.sh

set -e

# Build and measure current size
cargo build --release --example size_check --target x86_64-unknown-linux-musl
strip target/x86_64-unknown-linux-musl/release/examples/size_check
CURRENT_SIZE=$(stat -c%s target/x86_64-unknown-linux-musl/release/examples/size_check)

# Compare with baseline
BASELINE_SIZE=$(grep -o 'core = [0-9]*' ci/size-baselines.toml | cut -d' ' -f3)
GROWTH_PERCENT=$(echo "scale=2; ($CURRENT_SIZE - $BASELINE_SIZE) * 100 / $BASELINE_SIZE" | bc)

echo "Current size: $CURRENT_SIZE bytes"
echo "Baseline size: $BASELINE_SIZE bytes"
echo "Growth: $GROWTH_PERCENT%"

if (( $(echo "$GROWTH_PERCENT > 5.0" | bc -l) )); then
    echo "❌ Size growth exceeds 5% threshold"
    exit 1
else
    echo "✅ Size growth within acceptable limits"
fi
```

### 2. Size Budget Monitoring

```rust
// tests/size_budget.rs
#[test]
fn test_binary_size_budget() {
    use std::process::Command;
    
    // Build minimal binary
    let output = Command::new("cargo")
        .args(&["build", "--release", "--example", "size_check", 
                "--target", "x86_64-unknown-linux-musl"])
        .output()
        .expect("Failed to build size check binary");
    
    assert!(output.status.success(), "Build failed");
    
    // Measure size
    let size = std::fs::metadata(
        "target/x86_64-unknown-linux-musl/release/examples/size_check"
    ).unwrap().len();
    
    // Enforce size budget
    const MAX_SIZE: u64 = 102_400; // 100KB
    assert!(
        size <= MAX_SIZE,
        "Binary size {} exceeds budget {}",
        size, MAX_SIZE
    );
}
```

## Target Platforms & Sizes

| Platform | Core Library | CLI Binary | Notes |
|----------|-------------|------------|-------|
| `x86_64-unknown-linux-musl` | <100KB | <500KB | Primary target |
| `aarch64-apple-darwin` | <105KB | <520KB | Apple Silicon |
| `x86_64-apple-darwin` | <105KB | <520KB | Intel Mac |
| `x86_64-pc-windows-msvc` | <110KB | <540KB | Windows |
| `wasm32-unknown-unknown` | <80KB | N/A | Browser/WASM |
| `thumbv7em-none-eabihf` | <60KB | N/A | Embedded ARM |

## Continuous Optimization

### 1. Monthly Size Reviews

- Analyze symbol growth trends
- Identify optimization opportunities
- Review new dependencies
- Update size budgets as needed

### 2. Optimization Experiments

```rust
// Benchmark different approaches
use criterion::{criterion_group, criterion_main, Criterion};

fn parse_comparison(c: &mut Criterion) {
    let input = "subject | predicate | object";
    
    c.bench_function("parse_with_regex", |b| {
        b.iter(|| parse_with_regex(input))
    });
    
    c.bench_function("parse_with_memchr", |b| {
        b.iter(|| parse_with_memchr(input))
    });
}

criterion_group!(benches, parse_comparison);
criterion_main!(benches);
```

### 3. Size-Performance Trade-offs

Document decisions and trade-offs:

```markdown
## Size-Performance Trade-off Log

### 2025-05-26: Switch from regex to memchr
- **Size impact**: -15KB (-13% reduction)
- **Performance impact**: +8% faster parsing
- **Decision**: Accept slight API complexity for significant size/speed win

### 2025-05-20: Enable LTO fat
- **Size impact**: -8KB (-7% reduction)  
- **Build time impact**: +30s longer builds
- **Decision**: Accept longer CI builds for production size benefits
```

## Emergency Size Fixes

If binary size exceeds limits:

1. **Immediate**:
   - Revert recent changes
   - Disable optional features
   - Use smaller build profile

2. **Short-term**:
   - Profile and identify bloat
   - Replace heavy dependencies
   - Optimize hot paths

3. **Long-term**:
   - Redesign APIs for size
   - Consider feature splitting
   - Evaluate architecture changes

## Success Metrics

- **Core library**: Stays under 100KB (99% of releases)
- **CLI binary**: Stays under 500KB (99% of releases)
- **Growth rate**: <2% per month average
- **Regression detection**: 100% of PRs checked
- **Startup time**: <20ms cold start (related to size)

This approach ensures Triplettes remains lightweight and deployment-friendly across all target environments.