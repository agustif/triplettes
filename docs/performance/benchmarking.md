# Comprehensive Performance Benchmarking Guide

> **Goal**: Establish rigorous performance measurement and regression detection for Triplettes across all use cases  
> **Target**: >1000 MB/s parsing, O(1) memory usage, competitive with serde_json on flat data  
> **Strategy**: Multi-layered benchmarking from micro to macro, automated regression detection

## Overview

Performance benchmarking ensures Triplettes maintains its speed advantages while preventing regressions. Our strategy covers:

- **Micro-benchmarks**: Individual function performance (criterion)
- **Macro-benchmarks**: End-to-end CLI performance (hyperfine)  
- **Memory profiling**: Allocation patterns and peak usage
- **Comparison benchmarks**: vs JSON/YAML parsers
- **Real-world datasets**: Performance on actual use cases
- **Cross-platform testing**: Performance across target platforms

## Benchmark Infrastructure

### 1. Criterion Micro-Benchmarks

```rust
// crates/bench/src/lib.rs
use criterion::{criterion_group, criterion_main, BatchSize, Criterion, Throughput};
use std::fs;
use tt_core::{parse_line, to_string};
use serde_json;
use serde_yaml;

pub fn parse_benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group("parse_comparison");
    
    // Load test datasets
    let datasets = load_benchmark_datasets();
    
    for (name, data) in &datasets {
        let tt_data = &data.tt_content;
        let json_data = &data.json_content;
        let yaml_data = &data.yaml_content;
        
        // Set throughput for meaningful MB/s measurements
        group.throughput(Throughput::Bytes(tt_data.len() as u64));
        
        // Triplettes parsing
        group.bench_with_input(
            format!("{}_triplettes", name),
            tt_data,
            |b, data| {
                b.iter_batched(
                    || data.lines().collect::<Vec<_>>(),
                    |lines| {
                        for line in lines {
                            let _ = parse_line(line.trim());
                        }
                    },
                    BatchSize::SmallInput
                )
            }
        );
        
        // JSON parsing comparison
        group.bench_with_input(
            format!("{}_json", name), 
            json_data,
            |b, data| {
                b.iter(|| {
                    let _: serde_json::Value = serde_json::from_str(data).unwrap();
                })
            }
        );
        
        // YAML parsing comparison  
        group.bench_with_input(
            format!("{}_yaml", name),
            yaml_data, 
            |b, data| {
                b.iter(|| {
                    let _: serde_yaml::Value = serde_yaml::from_str(data).unwrap();
                })
            }
        );
    }
    
    group.finish();
}

pub fn serialize_benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group("serialize_comparison");
    
    // Create test triples
    let test_triples = create_test_triples(1000);
    
    group.throughput(Throughput::Elements(test_triples.len() as u64));
    
    group.bench_function("triplettes_serialize", |b| {
        b.iter(|| {
            for triple in &test_triples {
                let _ = to_string(triple);
            }
        })
    });
    
    // Compare with JSON serialization
    let json_objects = triples_to_json_objects(&test_triples);
    group.bench_function("json_serialize", |b| {
        b.iter(|| {
            for obj in &json_objects {
                let _ = serde_json::to_string(obj).unwrap();
            }
        })
    });
    
    group.finish();
}

pub fn escape_benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group("escape_processing");
    
    let test_cases = vec![
        ("no_escapes", "simple field value"),
        ("with_pipes", "field\\|with\\|pipes"),
        ("with_newlines", "field\\nwith\\nnewlines"),
        ("mixed_escapes", "complex\\|field\\nwith\\\\mixed"),
        ("heavy_escapes", "\\|\\|\\|\\n\\n\\n\\\\\\\\\\\\"),
    ];
    
    for (name, input) in test_cases {
        group.throughput(Throughput::Bytes(input.len() as u64));
        group.bench_function(name, |b| {
            b.iter(|| tt_core::parse::unescape::unescape(input))
        });
    }
    
    group.finish();
}

pub fn memory_allocation_benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_allocations");
    
    // Test zero-copy vs allocation scenarios
    let large_input = create_large_test_input(10_000);
    
    group.bench_function("parse_large_input", |b| {
        b.iter_batched(
            || large_input.clone(),
            |input| {
                for line in input.lines() {
                    let _ = parse_line(line);
                }
            },
            BatchSize::LargeInput
        )
    });
    
    group.finish();
}

criterion_group!(
    benches,
    parse_benchmarks,
    serialize_benchmarks, 
    escape_benchmarks,
    memory_allocation_benchmarks
);
criterion_main!(benches);
```

### 2. Dataset Management

```rust
// crates/bench/src/datasets.rs
use std::collections::HashMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct BenchmarkDataset {
    pub name: String,
    pub description: String,
    pub tt_content: String,
    pub json_content: String,
    pub yaml_content: String,
    pub size_category: SizeCategory,
    pub complexity: ComplexityLevel,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SizeCategory {
    Tiny,     // <1KB
    Small,    // 1-10KB  
    Medium,   // 10-100KB
    Large,    // 100KB-1MB
    XLarge,   // >1MB
}

#[derive(Debug, Clone, PartialEq)]
pub enum ComplexityLevel {
    Flat,        // Simple key-value pairs
    Nested,      // 2-3 levels of nesting
    Deep,        // 4+ levels of nesting
    Mixed,       // Combination of structures
}

pub fn load_benchmark_datasets() -> HashMap<String, BenchmarkDataset> {
    let mut datasets = HashMap::new();
    
    // Tiny config file
    datasets.insert("tiny_config".to_string(), BenchmarkDataset {
        name: "tiny_config".to_string(),
        description: "Small configuration with 5-10 settings".to_string(),
        tt_content: include_str!("../../bench_data/tiny_config.tt").to_string(),
        json_content: include_str!("../../bench_data/tiny_config.json").to_string(),
        yaml_content: include_str!("../../bench_data/tiny_config.yml").to_string(),
        size_category: SizeCategory::Tiny,
        complexity: ComplexityLevel::Flat,
    });
    
    // Medium application config
    datasets.insert("app_config".to_string(), BenchmarkDataset {
        name: "app_config".to_string(),
        description: "Medium application configuration".to_string(),
        tt_content: include_str!("../../bench_data/app_config.tt").to_string(),
        json_content: include_str!("../../bench_data/app_config.json").to_string(),
        yaml_content: include_str!("../../bench_data/app_config.yml").to_string(),
        size_category: SizeCategory::Medium,
        complexity: ComplexityLevel::Nested,
    });
    
    // Large log entries dataset
    datasets.insert("access_logs".to_string(), BenchmarkDataset {
        name: "access_logs".to_string(),
        description: "Large collection of web server access logs".to_string(),
        tt_content: include_str!("../../bench_data/access_logs.tt").to_string(),
        json_content: include_str!("../../bench_data/access_logs.json").to_string(),
        yaml_content: include_str!("../../bench_data/access_logs.yml").to_string(),
        size_category: SizeCategory::Large,
        complexity: ComplexityLevel::Flat,
    });
    
    // Deep nested structure
    datasets.insert("deep_nested".to_string(), BenchmarkDataset {
        name: "deep_nested".to_string(),
        description: "Deeply nested object structure (API response)".to_string(),
        tt_content: include_str!("../../bench_data/deep_nested.tt").to_string(),
        json_content: include_str!("../../bench_data/deep_nested.json").to_string(),
        yaml_content: include_str!("../../bench_data/deep_nested.yml").to_string(),
        size_category: SizeCategory::Medium,
        complexity: ComplexityLevel::Deep,
    });
    
    datasets
}

pub fn generate_synthetic_dataset(
    size: SizeCategory,
    complexity: ComplexityLevel,
    num_entries: usize
) -> BenchmarkDataset {
    // Generate synthetic test data for stress testing
    todo!("Implement synthetic data generation")
}
```

### 3. CLI End-to-End Benchmarks

```bash
#!/bin/bash
# scripts/benchmark_cli.sh

set -e

echo "=== Triplettes CLI Performance Benchmarks ==="

# Build optimized binary
cargo build --release --bin tt

HYPERFINE_OPTS="--warmup 3 --min-runs 10 --show-output"
TT_BIN="./target/release/tt"
BENCH_DATA="crates/bench/bench_data"

echo "## Parse Performance Comparison"
hyperfine $HYPERFINE_OPTS \
  --export-markdown results/parse_comparison.md \
  "$TT_BIN parse-core < $BENCH_DATA/medium.tt" \
  "jq -c . < $BENCH_DATA/medium.json >/dev/null" \
  "yq eval -o=json $BENCH_DATA/medium.yml >/dev/null"

echo "## DSL Normalization Performance"
hyperfine $HYPERFINE_OPTS \
  --export-markdown results/normalize_performance.md \
  "$TT_BIN norm < $BENCH_DATA/config.ttdsl" \
  "$TT_BIN norm --root app.settings < $BENCH_DATA/config.ttdsl"

echo "## Large File Processing"
hyperfine $HYPERFINE_OPTS \
  --export-markdown results/large_file_performance.md \
  "$TT_BIN parse-core < $BENCH_DATA/large_logs.tt" \
  "jq -c . < $BENCH_DATA/large_logs.json >/dev/null"

echo "## Memory Usage Analysis"
echo "### Triplettes"
/usr/bin/time -v $TT_BIN parse-core < $BENCH_DATA/large_logs.tt >/dev/null

echo "### JSON (jq)"
/usr/bin/time -v jq -c . < $BENCH_DATA/large_logs.json >/dev/null

echo "### YAML (yq)"
/usr/bin/time -v yq eval -o=json $BENCH_DATA/large_logs.yml >/dev/null
```

### 4. Memory Profiling

```rust
// crates/bench/src/memory_profile.rs
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct TrackingAllocator;

static ALLOCATED: AtomicUsize = AtomicUsize::new(0);
static PEAK_ALLOCATED: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for TrackingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ret = System.alloc(layout);
        if !ret.is_null() {
            let current = ALLOCATED.fetch_add(layout.size(), Ordering::SeqCst);
            let new_total = current + layout.size();
            
            // Update peak if necessary
            let peak = PEAK_ALLOCATED.load(Ordering::SeqCst);
            if new_total > peak {
                PEAK_ALLOCATED.store(new_total, Ordering::SeqCst);
            }
        }
        ret
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout);
        ALLOCATED.fetch_sub(layout.size(), Ordering::SeqCst);
    }
}

#[global_allocator]
static GLOBAL: TrackingAllocator = TrackingAllocator;

pub fn get_memory_stats() -> MemoryStats {
    MemoryStats {
        current_allocated: ALLOCATED.load(Ordering::SeqCst),
        peak_allocated: PEAK_ALLOCATED.load(Ordering::SeqCst),
    }
}

pub fn reset_memory_stats() {
    ALLOCATED.store(0, Ordering::SeqCst);
    PEAK_ALLOCATED.store(0, Ordering::SeqCst);
}

#[derive(Debug, Clone)]
pub struct MemoryStats {
    pub current_allocated: usize,
    pub peak_allocated: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tt_core::parse_line;

    #[test]
    fn test_memory_usage_parse() {
        reset_memory_stats();
        
        let test_input = "user | name | Alice";
        let _ = parse_line(test_input).unwrap();
        
        let stats = get_memory_stats();
        println!("Memory used for single parse: {} bytes", stats.peak_allocated);
        
        // Should be reasonable for a single parse
        assert!(stats.peak_allocated < 1024, "Single parse uses too much memory");
    }
    
    #[test] 
    fn test_memory_usage_large_dataset() {
        reset_memory_stats();
        
        let large_input = (0..10000)
            .map(|i| format!("user{} | name | User{}", i, i))
            .collect::<Vec<_>>()
            .join("\n");
            
        for line in large_input.lines() {
            let _ = parse_line(line).unwrap();
        }
        
        let stats = get_memory_stats();
        println!("Peak memory for 10k parses: {} bytes", stats.peak_allocated);
        
        // Should scale linearly, not exponentially
        let bytes_per_parse = stats.peak_allocated / 10000;
        assert!(bytes_per_parse < 200, "Memory usage per parse too high: {}", bytes_per_parse);
    }
}
```

### 5. Cross-Platform Performance Testing

```yaml
# .github/workflows/performance.yml
name: Performance Benchmarks

on:
  push:
    branches: [ main ]
  pull_request:
    branches: [ main ]

jobs:
  benchmark:
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
        rust: [stable]
    runs-on: ${{ matrix.os }}
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Install Rust
      uses: dtolnay/rust-toolchain@master
      with:
        toolchain: ${{ matrix.rust }}
    
    - name: Install hyperfine
      run: |
        if [[ "$RUNNER_OS" == "Linux" ]]; then
          wget https://github.com/sharkdp/hyperfine/releases/download/v1.16.1/hyperfine_1.16.1_amd64.deb
          sudo dpkg -i hyperfine_1.16.1_amd64.deb
        elif [[ "$RUNNER_OS" == "macOS" ]]; then
          brew install hyperfine
        elif [[ "$RUNNER_OS" == "Windows" ]]; then
          choco install hyperfine
        fi
    
    - name: Build release binary
      run: cargo build --release --bin tt
    
    - name: Run micro-benchmarks
      run: |
        cd crates/bench
        cargo bench --no-run  # Compile first
        cargo bench -- --output-format json | tee ../../benchmark_results_${{ matrix.os }}.json
    
    - name: Run CLI benchmarks
      shell: bash
      run: |
        chmod +x scripts/benchmark_cli.sh
        ./scripts/benchmark_cli.sh | tee cli_benchmark_results_${{ matrix.os }}.txt
    
    - name: Upload benchmark results
      uses: actions/upload-artifact@v3
      with:
        name: benchmark-results-${{ matrix.os }}
        path: |
          benchmark_results_*.json
          cli_benchmark_results_*.txt
          results/
    
    - name: Performance regression check
      if: github.event_name == 'pull_request'
      run: |
        python3 scripts/check_performance_regression.py \
          --current benchmark_results_${{ matrix.os }}.json \
          --baseline ci/performance_baseline_${{ matrix.os }}.json \
          --threshold 10  # Fail if >10% slower
```

### 6. Regression Detection

```python
#!/usr/bin/env python3
# scripts/check_performance_regression.py

import json
import sys
import argparse
from typing import Dict, Any, Optional

def load_benchmark_results(file_path: str) -> Dict[str, Any]:
    """Load benchmark results from JSON file."""
    try:
        with open(file_path, 'r') as f:
            return json.load(f)
    except FileNotFoundError:
        print(f"Warning: Baseline file {file_path} not found")
        return {}

def compare_benchmarks(current: Dict, baseline: Dict, threshold_percent: float) -> bool:
    """Compare current benchmarks against baseline, return True if regression detected."""
    regressions = []
    
    for bench_name, current_data in current.items():
        if bench_name not in baseline:
            continue
            
        baseline_data = baseline[bench_name]
        
        # Compare throughput (higher is better)
        if 'throughput' in current_data and 'throughput' in baseline_data:
            current_throughput = current_data['throughput']['per_iteration']
            baseline_throughput = baseline_data['throughput']['per_iteration']
            
            regression_percent = ((baseline_throughput - current_throughput) / baseline_throughput) * 100
            
            if regression_percent > threshold_percent:
                regressions.append({
                    'benchmark': bench_name,
                    'metric': 'throughput',
                    'regression_percent': regression_percent,
                    'current': current_throughput,
                    'baseline': baseline_throughput
                })
        
        # Compare execution time (lower is better)
        if 'mean' in current_data and 'mean' in baseline_data:
            current_time = current_data['mean']['estimate']
            baseline_time = baseline_data['mean']['estimate']
            
            regression_percent = ((current_time - baseline_time) / baseline_time) * 100
            
            if regression_percent > threshold_percent:
                regressions.append({
                    'benchmark': bench_name,
                    'metric': 'execution_time', 
                    'regression_percent': regression_percent,
                    'current': current_time,
                    'baseline': baseline_time
                })
    
    if regressions:
        print("🚨 Performance regressions detected:")
        for reg in regressions:
            print(f"  {reg['benchmark']} ({reg['metric']}): {reg['regression_percent']:.1f}% slower")
            print(f"    Current: {reg['current']:.3f}, Baseline: {reg['baseline']:.3f}")
        return True
    else:
        print("✅ No significant performance regressions detected")
        return False

def main():
    parser = argparse.ArgumentParser(description='Check for performance regressions')
    parser.add_argument('--current', required=True, help='Current benchmark results JSON')
    parser.add_argument('--baseline', required=True, help='Baseline benchmark results JSON')  
    parser.add_argument('--threshold', type=float, default=10.0, help='Regression threshold (percent)')
    
    args = parser.parse_args()
    
    current = load_benchmark_results(args.current)
    baseline = load_benchmark_results(args.baseline)
    
    if not baseline:
        print("No baseline data available, skipping regression check")
        return 0
    
    has_regression = compare_benchmarks(current, baseline, args.threshold)
    
    return 1 if has_regression else 0

if __name__ == '__main__':
    sys.exit(main())
```

### 7. Performance Optimization Targets

```rust
// crates/bench/src/targets.rs
use std::time::Duration;

pub struct PerformanceTargets;

impl PerformanceTargets {
    // Parsing speed targets (MB/s)
    pub const MIN_PARSE_SPEED_FLAT: f64 = 800.0;      // vs ~600 for serde_json
    pub const MIN_PARSE_SPEED_NESTED: f64 = 400.0;    // Complex structures
    pub const MIN_PARSE_SPEED_LOGS: f64 = 1000.0;     // Repetitive flat data
    
    // Memory usage limits (bytes)
    pub const MAX_MEMORY_PER_PARSE: usize = 512;      // Single triple parse
    pub const MAX_PEAK_MEMORY_10K: usize = 1024 * 1024; // 1MB for 10k parses
    
    // CLI performance targets
    pub const MAX_STARTUP_TIME: Duration = Duration::from_millis(50);
    pub const MAX_SMALL_FILE_TIME: Duration = Duration::from_millis(10);
    
    // Comparison targets (vs competition)
    pub const MIN_JSON_SPEEDUP_FLAT: f64 = 1.2;       // 20% faster than JSON
    pub const MIN_YAML_SPEEDUP: f64 = 8.0;            // 8x faster than YAML
    
    pub fn check_targets(results: &BenchmarkResults) -> Vec<TargetViolation> {
        let mut violations = Vec::new();
        
        // Check parsing speed
        if results.parse_speed_flat < Self::MIN_PARSE_SPEED_FLAT {
            violations.push(TargetViolation {
                metric: "Parse Speed (Flat)".to_string(),
                expected: Self::MIN_PARSE_SPEED_FLAT,
                actual: results.parse_speed_flat,
                severity: Severity::Critical,
            });
        }
        
        // Check memory usage
        if results.memory_per_parse > Self::MAX_MEMORY_PER_PARSE {
            violations.push(TargetViolation {
                metric: "Memory per Parse".to_string(),
                expected: Self::MAX_MEMORY_PER_PARSE as f64,
                actual: results.memory_per_parse as f64,
                severity: Severity::High,
            });
        }
        
        violations
    }
}

#[derive(Debug)]
pub struct BenchmarkResults {
    pub parse_speed_flat: f64,
    pub parse_speed_nested: f64, 
    pub memory_per_parse: usize,
    pub startup_time: Duration,
}

#[derive(Debug)]
pub struct TargetViolation {
    pub metric: String,
    pub expected: f64,
    pub actual: f64,
    pub severity: Severity,
}

#[derive(Debug, PartialEq)]
pub enum Severity {
    Low,
    Medium, 
    High,
    Critical,
}
```

### 8. Real-World Performance Testing

```bash
#!/bin/bash
# scripts/real_world_benchmark.sh

echo "=== Real-World Performance Testing ==="

# Download real datasets for testing
mkdir -p test_data/real

# Kubernetes manifests (YAML -> TT conversion performance)
curl -s https://raw.githubusercontent.com/kubernetes/examples/master/guestbook/all-in-one/guestbook-all-in-one.yaml \
  > test_data/real/k8s_manifests.yaml

# Large JSON API response  
curl -s https://jsonplaceholder.typicode.com/posts > test_data/real/api_posts.json

# Convert to TT format for comparison
./target/release/tt convert yaml test_data/real/k8s_manifests.yaml > test_data/real/k8s_manifests.tt
./target/release/tt convert json test_data/real/api_posts.json > test_data/real/api_posts.tt

echo "## Large YAML Processing"
hyperfine --warmup 2 \
  "./target/release/tt norm < test_data/real/k8s_manifests.tt" \
  "yq eval '.' test_data/real/k8s_manifests.yaml > /dev/null"

echo "## JSON API Response Processing"  
hyperfine --warmup 2 \
  "./target/release/tt parse-core < test_data/real/api_posts.tt" \
  "jq '.' test_data/real/api_posts.json > /dev/null"

echo "## File Size Comparison"
echo "K8s Manifests:"
wc -c test_data/real/k8s_manifests.{yaml,tt}
echo "API Posts:"
wc -c test_data/real/api_posts.{json,tt}
```

## Performance Measurement Workflow

### Local Development
```bash
# Quick performance check
cargo bench --package bench

# Detailed CLI benchmarks
./scripts/benchmark_cli.sh

# Memory profiling with valgrind
valgrind --tool=massif ./target/release/tt parse-core < large_file.tt
ms_print massif.out.* | head -20

# Check targets
cargo test performance_targets
```

### CI Integration
1. **Baseline establishment**: Store performance baselines in `ci/performance_baselines/`
2. **Regression detection**: Fail PRs that regress >10% without justification
3. **Performance tracking**: Graph performance trends over time
4. **Platform comparison**: Ensure consistent performance across OS/arch

### Success Metrics
- **Parse speed**: >800 MB/s on flat data, competitive with serde_json
- **Memory efficiency**: O(1) usage pattern, <512 bytes per triple
- **CLI responsiveness**: <50ms startup, <10ms for small files
- **Cross-platform consistency**: <20% variance between platforms
- **Regression prevention**: 100% of performance-impacting PRs caught

This comprehensive benchmarking strategy ensures Triplettes maintains its performance edge while providing clear measurement and optimization guidance.