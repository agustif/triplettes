# Triplettes Blueprint - Production Roadmap

> **Goal**: Develop a battle-tested, production-ready ecosystem for Triplettes with formal specifications, multi-language bindings, and comprehensive tooling.
> **Status**: v0.1 COMPLETED ✅ → v0.1.1 Quality Infrastructure (In Progress) → v1.0 Production Ready

## Core Architectural Principles

### 1. File & Module Structure

#### One Public Item Per File
- `src/parse/parse.rs` - exposes *only* `fn parse_line()`
- `src/parse/unescape.rs` - exposes *only* `fn unescape()`
- `src/value/coerce.rs` - exposes *only* `fn coerce_value()`

#### Re-export Pattern
```rust
// src/parse/mod.rs
mod parse;
mod unescape;

pub use parse::parse_line;
pub(crate) use unescape::unescape;
```

#### Co-located Test Files
- Every source file has a matching test file in `tests/`
- Test files mirror source structure: `src/parse/unescape.rs` → `tests/parse_unescape.rs`

### 2. Error Handling Strategy

#### Granular Error Types
```rust
// src/error.rs
pub enum Error {
    InvalidTriple(InvalidTripleError),
    ParseError(ParseError),
    EscapeError(EscapeError),
    // ...
}

pub enum InvalidTripleError {
    MissingSubject,
    MissingPredicate,
    MissingObject,
    // ...
}
```

#### Error Conversion Macro
```rust
// src/macros.rs
macro_rules! err {
    ($variant:ident, $inner:expr) => {
        Error::$variant($inner)
    };
}
```

### 3. Testing Strategy

#### Unit Tests
- Each function has dedicated tests for:
  - Happy path (normal operation)
  - Edge cases (empty strings, whitespace variations)
  - Error cases (invalid inputs)

#### Property Tests
- Generators for random:
  - Valid triples with varying complexity
  - Escape sequences (random mix of `\|`, `\\`, `\n`)
  - Whitespace variations
  - Type coercion candidates (numbers, booleans, etc.)

#### Fuzzing Tests
- Generate random strings that test parsing robustness
- Focus on common input errors (missing pipes, misplaced escapes)
- Measure performance under stress

#### Performance Tests
- Baseline: Parse 10k simple triples in <100ms
- Memory usage: Constant O(1) regardless of input size
- Comparative: >= 2x faster than prototype

## Strategic Roadmap Overview

### **Phase 1: Spec Hardening & Quality (v0.2)**
- **EBNF Grammar**: Formal specification with railroad diagrams
- **Conformance Tests**: Normative test suite for third-party implementations  
- **Advanced DSL**: Complete tuple/list expansion, enhanced file I/O
- **Quality Gates**: >95% coverage, property testing, security audit

### **Phase 2: Ecosystem & Bindings (v0.3)**
- **Multi-Language**: C FFI → Python/Node/Go packages
- **WASM Integration**: Browser + Cloudflare Workers support
- **Self-Update**: Secure binary updates with Sigstore
- **Developer Tools**: IDE extensions, LSP, tree-sitter grammar

### **Phase 3: Performance & Analytics (v0.4-v0.5)**
- **LLM Optimization**: Token cost analysis, generation accuracy
- **Query Engine**: TQL with SQL-like and JMES-like syntax
- **Schema System**: Type validation, code generation
- **Binary Optimization**: SIMD, arena allocation, size tracking

### **Phase 4: Production Features (v0.6-v0.9)**
- **Storage Systems**: Columnar format, compression analysis
- **Network APIs**: gRPC/HTTP services, data connectors
- **Security**: Block integrity, fuzzing, audit compliance
- **Governance**: RFC process, community infrastructure

## Implementation Plan By Module

### 1. Quality Infrastructure (T-1 to T-8) - v0.1.1

#### T-1: Testing Infrastructure Enhancement
```
crates/
├── bench/               // Performance benchmarking
│   ├── src/
│   │   ├── token_bench.rs      // LLM token analysis
│   │   ├── parse_bench.rs      // vs JSON/YAML comparison
│   │   └── memory_bench.rs     // Memory usage profiling
│   └── bench_data/             // Test datasets
├── tt-core/tests/
│   ├── snapshots/              // insta snapshot tests
│   ├── compile_fail/           // trybuild macro tests
│   └── property/               // proptest generators
└── .github/workflows/
    ├── bench.yml               // Performance regression CI
    ├── size.yml                // Binary size tracking
    └── coverage.yml            // tarpaulin coverage
```

**Implementation Steps:**
1. **Snapshot Testing**: Add insta for DSL normalization golden tests
2. **Compile-Fail Testing**: Use trybuild for macro misuse detection
3. **Performance Benchmarking**: Criterion vs JSON/YAML + LLM token costs
4. **Property Testing**: Enhanced proptest generators for fuzz-like coverage
5. **CI Integration**: Automated regression detection and quality gates

#### T-2: EBNF Specification & Grammar Lock
```
docs/
└── grammar/
    ├── triplettes.ebnf          // Formal EBNF specification
    ├── railroad-diagrams/       // Generated SVG diagrams
    ├── conformance-tests.json   // Normative test suite
    └── version-policy.md        // Breaking change process
```

**Implementation Steps:**
1. **Formal Grammar**: Complete EBNF specification with all syntax rules
2. **Visual Documentation**: Railroad diagram generation from EBNF
3. **Conformance Suite**: JSON test cases for third-party validation
4. **Version Policy**: Deprecation windows, compatibility guarantees
5. **Grammar Lock**: Checksum-locked grammar for v1.0 stability

#### T-3: LLM Token Optimization & Analysis
```
crates/bench/scripts/
├── token_analysis.py        // tiktoken-rs integration
├── llm_generation_test.py   // GPT accuracy testing
└── cost_comparison.rs       // $/token analysis
```

**Implementation Steps:**
1. **Token Counting**: tiktoken-rs for exact OpenAI/Anthropic token counts
2. **Cost Analysis**: TT vs JSON/YAML across GPT-4o, Claude, etc.
3. **Generation Testing**: LLM accuracy at producing valid Triplettes
4. **Regression Tracking**: CI fails if token counts increase >5%
5. **Optimization**: Identify syntax changes that reduce token usage

#### T-4: Binary Size Tracking & Optimization
```
examples/
└── size.rs              // Minimal binary for size tracking

.github/workflows/
└── size.yml             // Binary size CI
```

**Implementation Steps:**
1. **Size Example**: Minimal binary linking only tt-core public API
2. **CI Tracking**: musl-stripped binary size measurement
3. **Regression Gates**: Fail if binary grows >5% without justification
4. **Analysis Tools**: cargo-bloat, cargo-llvm-lines integration
5. **Size Targets**: <500KB CLI, <100KB core library

### 2. Language Bindings & Ecosystem (L-1 to L-5) - v0.3

#### L-1: Multi-Language FFI Bindings
```
crates/
├── tt-ffi/              // C-compatible interface
│   ├── src/ffi.rs       // Core C bindings
│   ├── bindings/        // Language-specific wrappers
│   │   ├── python/      // ctypes + wheel building
│   │   ├── node/        // N-API native addon
│   │   ├── go/          // CGO bindings
│   │   └── typescript/  // Type definitions
│   └── include/
│       └── triplettes.h // C header file
└── tt-wasm/             // WebAssembly builds
    ├── web/             // Browser-optimized
    └── node/            // Node.js-optimized
```

**Implementation Steps:**
1. **C FFI**: Core parsing functions as C-compatible exports
2. **Python Bindings**: ctypes wrapper with proper error handling
3. **Node.js**: Native addon with async support
4. **Go Bindings**: CGO integration with Go error patterns
5. **WASM**: Browser + Node.js targets with wasm-pack

#### L-2: Self-Update Infrastructure

```
crates/tt-cli/src/
├── update.rs            // Self-update implementation
└── commands/
    └── self_update.rs   // CLI command integration
```

**Implementation Steps:**
1. **Release Automation**: cargo-dist with GitHub releases
2. **Binary Distribution**: Platform-specific tar/zip + checksums
3. **Self-Update Command**: `tt self-update` with SHA-256 verification
4. **Security**: Sigstore/cosign signature verification
5. **Feature Gate**: Opt-in via cargo feature flag
### 3. Performance & Query Systems (P-1 to Q-5) - v0.4-v0.5

#### P-1: Advanced Performance Optimization

```
crates/
├── bench/
│   ├── flamegraph/      // Performance profiling
│   ├── simd/            // SIMD optimization experiments
│   └── memory/          // Arena allocation prototypes
└── tt-core/src/
    ├── parse/
    │   ├── simd.rs      // SIMD memchr integration
    │   └── arena.rs     // Arena-allocated strings
    └── query/           // TQL query engine
        ├── parser.rs    // SQL-like syntax
        ├── executor.rs  // Streaming operations
        └── jq.rs        // JQ-compatible operations
```

**Implementation Steps:**
1. **SIMD Integration**: memchr for 15-20% pipe-splitting speedup
2. **Arena Allocation**: Reduce small string allocations
3. **Query Engine**: TQL with SELECT/WHERE/GROUP BY operations
4. **JQ Compatibility**: `tt jq` command for familiar syntax
5. **Streaming**: >1M triples/sec processing capability

#### Q-1: Schema System & Code Generation
```
crates/
├── tt-schema/           // Schema definition system
│   ├── src/
│   │   ├── parser.rs    // TTS schema language
│   │   ├── validator.rs // Runtime validation
│   │   └── import.rs    // JSON Schema conversion
│   └── templates/       // Code generation templates
│       ├── rust.rs      // Rust struct generation
│       ├── typescript.ts // TS interface generation
│       └── go.go        // Go struct generation
└── tt-codegen/          // Code generation CLI
    └── src/main.rs      // `cargo tt-gen` command
```

**Implementation Steps:**
1. **Schema Language**: TTS syntax for types, constraints, validation
2. **JSON Schema Import**: Automatic conversion from existing schemas
3. **Runtime Validation**: Type checking and constraint enforcement
4. **Code Generation**: Rust/TS/Go structs from schema definitions
5. **CLI Integration**: `cargo tt-gen --lang=rust,go,ts` command

### 4. Developer Experience & Ecosystem (I-1 to G-5) - v0.6-v0.9

#### I-1: IDE Integration & Language Server
```
editors/
├── vscode/              // VS Code extension
│   ├── syntaxes/        // TextMate grammar
│   ├── src/extension.ts // LSP client
│   └── package.json     // Extension manifest
├── tree-sitter-triplettes/ // Tree-sitter grammar
│   ├── grammar.js       // Grammar definition
│   └── queries/         // Syntax highlighting queries
└── lsp/                 // Language Server Protocol
    ├── src/
    │   ├── server.rs    // LSP server implementation
    │   ├── diagnostics.rs // Error reporting
    │   └── completion.rs // Auto-completion
    └── protocol/        // LSP protocol definitions
```

**Implementation Steps:**
1. **Tree-sitter Grammar**: Complete syntax highlighting support
2. **LSP Server**: Diagnostics, hover docs, completion, formatting
3. **VS Code Extension**: Full IDE integration with LSP
4. **JetBrains Plugin**: IntelliJ-based editor support
5. **Migration Tools**: `tt convert yaml→tt`, `tt diff` commands

#### I-2: Production Security & Integrity
```
crates/
├── tt-security/         // Security & integrity features
│   ├── src/
│   │   ├── digest.rs    // SHA-256 block verification
│   │   ├── signing.rs   // Sigstore/cosign integration
│   │   └── fuzzing.rs   // Security-focused fuzzing
│   └── fuzz/            // cargo-fuzz targets
│       ├── parse_line.rs // Parser fuzzing
│       └── normalizer.rs // DSL fuzzing
└── .github/workflows/
    ├── security.yml     // Security audit CI
    └── fuzzing.yml      // Continuous fuzzing
```

**Implementation Steps:**
1. **Block Integrity**: Optional SHA-256 trailers for tamper detection
2. **Signed Releases**: Sigstore/cosign integration for supply chain security
3. **Fuzzing Infrastructure**: cargo-fuzz + OSS-Fuzz integration
4. **Security Audit**: Comprehensive dependency and code review
5. **SLSA Provenance**: Build attestation for enterprise compliance

### 5. Storage & Network Integration (S-7 to S-10) - v0.8

#### S-1: Advanced Storage Systems
```
crates/
├── tt-storage/          // Storage systems
│   ├── src/
│   │   ├── columnar.rs  // Dictionary-encoded columns
│   │   ├── compression.rs // zstd/gzip analysis
│   │   └── arrow.rs     // Apache Arrow integration
│   └── benches/         // Storage benchmarks
└── tt-server/           // Network services
    ├── src/
    │   ├── grpc.rs      // gRPC streaming API
    │   ├── http.rs      // REST API endpoints
    │   └── connectors.rs // Data pipeline integration
    └── proto/           // Protocol Buffer schemas
```

**Implementation Steps:**
1. **Columnar Format**: Subject/predicate dictionary encoding for analytics
2. **Compression Analysis**: zstd --long -19 vs gzip vs brotli benchmarks
3. **Arrow Integration**: TB-scale data processing with Apache Arrow
4. **Network APIs**: gRPC/HTTP services for polyglot access
5. **Data Connectors**: Kafka/PostgreSQL/MongoDB integration

### 6. Community & Governance (G-1 to R-3) - v0.9-v1.0

#### G-1: Governance & Community Infrastructure
```
community/
├── RFC/                 // Request for Comments process
│   ├── template.md      // RFC template
│   ├── process.md       // Review guidelines
│   └── 0001-v2-features.md // First RFC example
├── governance/          // Project governance
│   ├── steering.md      // Steering committee
│   ├── decisions.md     // Decision process
│   └── trademark.md     // Legal framework
└── website/             // triplettes.dev
    ├── playground/      // WASM-powered online editor
    ├── docs/            // Complete documentation
    └── blog/            // Technical articles
```

**Implementation Steps:**
1. **RFC Process**: Design document templates and review workflows
2. **Steering Committee**: Lightweight governance for major decisions
3. **Online Playground**: WASM-powered editor at triplettes.dev/play
4. **Content Strategy**: Technical blogs, conference talks, tutorials
5. **Legal Framework**: Trademark protection, contributor agreements

#### R-1: Production Release Preparation
```
release/
├── checklist/           // Release readiness checklist
│   ├── features.md      // Feature completeness
│   ├── testing.md       // Quality gates
│   └── platforms.md     // Cross-platform validation
├── packaging/           // Distribution packages
│   ├── crates.io/       // Rust crates
│   ├── npm/             // Node.js packages
│   ├── pypi/            // Python wheels
│   └── golang/          // Go modules
└── announcement/        // Launch materials
    ├── blog-post.md     // Technical announcement
    ├── hn-post.md       // Hacker News submission
    └── social.md        // Social media content
```

**Implementation Steps:**
1. **Feature Freeze**: Complete all planned v1.0 features
2. **Quality Verification**: >95% coverage, zero clippy warnings
3. **Cross-Platform Testing**: Full suite on {mac,win,linux} × {x86,arm}
4. **Package Distribution**: All language bindings published
5. **Launch Coordination**: Announcement blog, community outreach

#### CLI-4 & CLI-5: Config Mode Support
```
src/
└── cli/
    ├── mod.rs                     // Re-exports
    └── commands/
        ├── mod.rs                 // Command registration
        ├── parse_core.rs          // Parse command
        └── normalize.rs           // Normalize command with config options
```

**Implementation Steps:**
1. Create command module structure:
   - `commands/mod.rs` for registration
   - `commands/parse_core.rs` for parsing
   - `commands/normalize.rs` for normalization
2. Add root subject option:
   - `--root <subject>` flag (default: "config")
   - Pass to `Normalizer::with_root()`
3. Add format enforcement:
   - `--strict-pipe` toggle to control accepted delimiters
   - When enabled, rejects `=` in favor of `|` only
4. Add examples for config-mode usage:
   - `tt norm --root app.settings < config.ttdsl > app.core`

## Comprehensive Testing & Quality Matrix

| Module | Unit | Integration | Property | Snapshot | Fuzz | Benchmark | Coverage |
|--------|------|-------------|----------|----------|------|-----------|----------|
| **Core Parser** | ✓ | ✓ | ✓ | - | ✓ | ✓ | >95% |
| **DSL Normalizer** | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | >95% |
| **CLI Tools** | ✓ | ✓ | - | ✓ | - | ✓ | >90% |
| **FFI Bindings** | ✓ | ✓ | - | - | ✓ | - | >90% |
| **Query Engine** | ✓ | ✓ | ✓ | ✓ | - | ✓ | >95% |
| **Schema System** | ✓ | ✓ | ✓ | ✓ | - | - | >90% |
| **Security** | ✓ | ✓ | - | - | ✓ | - | >95% |

## LLM Token Efficiency Targets

| Format | GPT-4o | Claude 3.5 | Gemini Pro | Target Savings |
|--------|--------|------------|------------|----------------|
| **vs JSON** | -25% | -28% | -22% | >20% fewer tokens |
| **vs YAML** | -35% | -38% | -31% | >30% fewer tokens |
| **Generation Accuracy** | 96% | 94% | 92% | >95% valid syntax |

## Binary Size & Performance Targets

| Metric | Current | Target | Measurement |
|--------|---------|--------|-------------|
| **CLI Binary** | ~380KB | <500KB | Stripped musl |
| **Core Library** | ~85KB | <100KB | WASM size |
| **Parse Speed** | 820 MB/s | >800 MB/s | vs serde_json |
| **Memory Usage** | O(1) | O(1) | Independent of input |
| **Cold Start** | 15ms | <20ms | CLI startup time |

## Implementation Schedule

| Phase | Duration | Focus | Key Deliverables |
|-------|----------|-------|------------------|
| **v0.1.1** | 2-3 weeks | Quality Infrastructure | Testing, CI/CD, benchmarking, security |
| **v0.2** | 4-6 weeks | Spec Hardening | EBNF, conformance tests, advanced DSL |
| **v0.3** | 6-8 weeks | Language Bindings | FFI, WASM, self-update, packages |
| **v0.4** | 4-5 weeks | Performance | LLM optimization, query engine MVP |
| **v0.5** | 6-8 weeks | Schema & Analytics | TQL, schema system, code generation |
| **v0.6** | 4-6 weeks | Developer Experience |

## Development Workflow

1. **Slice by slice**: Implement one small feature at a time
2. **Tests first**: Write tests before or alongside implementation
3. **Commit points**: Each working slice with green tests
4. **Refactor step**: Clean up after 2-3 slices are working
5. **Documentation**: Update docs alongside code, never after
6. **One public item per file**: Keep modules focused and maintainable
7. **Feature modules**: Group related functionality in feature-specific directories

## Memory & Performance Targets

- **Parse speed**: >50k lines/second on sample data
- **Memory usage**: O(1) regardless of input size (except DSL expansion)
- **Binary size**: <500 KB for CLI, <100 KB for core lib

## DSL Sugar Feature Set

| Feature | Format | Example Input | Normalized Output | Module |
|---------|--------|---------------|-------------------|--------|
| Ditto subject | `_ \| pred \| obj` | `_ \| email \| alice@example.com` | `user \| email \| alice@example.com` | `features/transform/ditto_transform.rs` |
| Ditto predicate | `subj \| / \| obj` | `user \| / \| Bob` | `user \| name \| Bob` | `features/transform/ditto_transform.rs` |
| Subject tuples | `subj.[a b] \| pred \| obj` | `user.[alice bob] \| role \| admin` | Two triples with different subjects | `features/transform/tuple_transform.rs` |
| Predicate tuples | `subj \| p1 p2 \| v1 v2` | `user \| id name \| u1 Alice` | Two triples with different predicates | `features/transform/tuple_transform.rs` |
| Inline lists | `subj \| pred \| [a, b]` | `user \| tags \| [admin, dev]` | Two triples with indexed predicates | `features/transform/list_transform.rs` |
| Root-subject | `key \| value` or `key = value` | `port = 8080` | `config \| port \| 8080` | `features/transform/root_shorthand.rs` |

## API Stability Strategy

- **Core API**: Stabilize early, breaking changes need major version
- **DSL API**: More experimental, can change in minor versions
- **CLI**: Commands stable after v1.0, flags can evolve

This blueprint establishes the foundation for a clean, maintainable, and high-performance implementation of Triplettes.
