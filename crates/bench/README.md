# Triplettes Benchmarking Suite

This crate contains performance benchmarking tools for the Triplettes project, focusing on both raw performance and LLM token efficiency.

## Benchmark Categories

### 1. Parsing Performance
Measures and compares parsing speed between Triplettes, JSON, and YAML across different dataset sizes and structures.

### 2. LLM Token Analysis
Analyzes the token efficiency of Triplettes compared to JSON and YAML for LLM prompts, including cost calculations for various models.

### 3. Serialization Performance
Tests the speed of converting in-memory data structures back to serialized formats.

### 4. Escape Sequence Processing
Measures the performance impact of various escape sequences on parsing speed.

## Running Benchmarks

```bash
# Run all benchmarks
cargo bench

# Run specific benchmark with verbose output
cargo bench --bench bench -- --verbose

# Run specific benchmark group
cargo bench --bench bench -- parse_tiny
```

## Key Findings

### Parsing Performance
- JSON is fastest for parsing (expected due to mature implementation)
- Triplettes is significantly faster than YAML
- Flat data parsing scales efficiently

### LLM Token Efficiency
- Triplettes uses ~15-17% fewer tokens than JSON for config data
- GPT-4o cost savings: ~3% for config data vs JSON
- YAML remains most token-efficient for certain dataset types

### Future Optimizations
See the [optimization guide](../../docs/performance/optimization.md) for strategies to improve performance further.

## Benchmark Data

The `bench_data` directory contains sample datasets of different types and sizes:
- `tiny.tt/json/yml`: Small config-like dataset
- Generated datasets in benchmarks:
  - Config datasets: Application configuration
  - Log datasets: Log-like data with timestamps, levels, etc.

## Adding New Benchmarks

1. Add a new benchmark function to `benches/bench.rs`
2. Use the Dataset struct for consistent data handling
3. Add your benchmark to the criterion_group! macro:
   ```rust
   criterion_group!(
       benches,
       bench_parsing,
       bench_tokens,
       bench_cost,
       bench_escape_sequences,
       bench_serialization,
       your_new_benchmark
   );
   ```

## HTML Reports

Criterion generates HTML reports in `target/criterion/`. Open `target/criterion/report/index.html` to view detailed performance graphs and statistics.