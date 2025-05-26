# Triplettes Comprehensive Roadmap - Task Board

> **Status**: v0.1.1 Quality Tooling → v1.0 Production Ready  
> **Current Sprint**: Quality Infrastructure & Spec Hardening  
> **Goal**: Battle-tested parser, formal spec, multi-language ecosystem

---

## 🎯 **ACTIVE SPRINT - v0.1.1 QUALITY INFRASTRUCTURE**

### ☐ **P0: Testing Infrastructure (In Progress)**
- [ ] **T-1** Add insta for snapshot testing of DSL normalization - ½d
  - [ ] file: `crates/tt-dsl/tests/snapshots/` - golden DSL → Core examples
  - [ ] test: normalize config shorthand, ditto tokens, verify output
  - [ ] verify: `cargo insta test` and `cargo insta review` workflow

- [ ] **T-2** Setup trybuild for compile-fail macro tests - ½d
  - [ ] file: `crates/tt-core/tests/compile_fail/` - macro misuse tests
  - [ ] test: `triple!()` with wrong argument types
  - [ ] test: `err!()` with invalid error variants

- [x] **T-3** Integrate criterion for performance benchmarks - 1d
  - [x] file: `crates/bench/` - dedicated benchmark crate
  - [x] bench: parse_line vs serde_json vs serde_yaml
  - [x] bench: token counting with tiktoken-rs (LLM cost analysis)
  - [x] output: HTML reports, regression detection

- [ ] **T-4** Add proptest for enhanced property testing - ½d
  - [ ] replace quickcheck with proptest in workspace deps
  - [ ] generators: random valid triples, escape sequences
  - [ ] invariant: `to_string(parse_line(x)) == canonical(x)`

### ☐ **P0: CI/CD Pipeline Enhancement**
- [ ] **T-5** Enhance GitHub Actions with quality gates - 1d
  - [ ] job: matrix testing (mac/linux/windows, x86/arm)
  - [ ] job: no-std compatibility verification
  - [ ] job: security audit (cargo audit + deny)
  - [ ] gate: fail on clippy warnings, format issues

- [ ] **T-6** Add coverage reporting with tarpaulin - ½d
  - [ ] install: `cargo install cargo-tarpaulin`
  - [ ] ci: `cargo tarpaulin --out xml --output-dir coverage/`
  - [ ] target: >90% test coverage
  - [ ] integrate: codecov.io or similar

- [ ] **T-7** Binary size tracking and regression detection - 1d
  - [ ] file: `examples/size.rs` - minimal binary linking only tt-core
  - [ ] ci: build stripped musl binary, track size changes
  - [ ] gate: fail if binary grows >5% without justification
  - [ ] tools: cargo-bloat, cargo-llvm-lines analysis

- [ ] **T-8** Performance regression detection - ½d
  - [ ] ci: criterion baseline comparison against main branch
  - [ ] gate: fail if performance degrades >10%
  - [ ] tools: criterion-compare-action integration

- [ ] **T-9** Improve `tt-stream` crate (streaming reader for large/continuous data) - 1d
  - [ ] [A] Document or adjust comment-skipping logic in `TripleStream::read_meaningful_line` (only `@` headers skipped).
  - [ ] [B] Refactor `read_meaningful_line` to use `core::mem::take(&mut self.buffer)` and avoid extra allocation/clone.
  - [ ] [C] Enhance `RawTripleStream::fill_buf` to auto-grow the ring buffer (e.g. double capacity) or emit `LineTooLong` when a line exceeds capacity.
  - [ ] [D] Cache the first `memchr` result in the wrapped-case loop of `find_newline` to reduce redundant searches.
  - [ ] [E] Add `log::trace!` hooks (behind a feature flag) for ring-buffer start/end indices for diagnostics.
  - [ ] [F] Update public API docs to explicitly mention skipped whitespace-only and `@` header lines.
  - [ ] [G] Add `proptest`-based tests simulating random chunk boundaries to ensure consistency under partial reads.

---

## 🚀 **MILESTONE ROADMAP - v0.2 → v1.0**

### **v0.2 SPEC HARDENING (4-6 weeks)**

#### **EBNF & Formal Grammar**
- [ ] **S-1** Publish formal EBNF specification - 2d
  - [ ] file: `docs/grammar/triplettes.ebnf` - complete grammar
  - [ ] generate: railroad diagram SVGs via railroad-diagrams
  - [ ] verify: grammar parses all test cases correctly
  - [ ] commit: lock grammar with checksum for v1.0 compatibility

- [ ] **S-2** Create normative test suite - 3d
  - [ ] file: `tests/conformance/` - golden test cases
  - [ ] format: JSON with input → expected AST mappings
  - [ ] coverage: all escape sequences, edge cases, error conditions
  - [ ] publish: for third-party implementation validation

- [ ] **S-3** Formal version negotiation - 1d
  - [ ] header: `@triplettes 1.1` → backwards compatibility rules
  - [ ] policy: deprecation windows, breaking change process
  - [ ] implement: version checking in parser

#### **Advanced DSL Features**
- [ ] **S-4** Complete tuple expansion implementation - 2d
  - [ ] subject tuples: `user.[alice bob] | role | admin`
  - [ ] predicate tuples: `user | name email | Alice alice@example.com`
  - [ ] validation: tuple length matching, error handling

- [ ] **S-5** Implement inline lists - 1d
  - [ ] syntax: `user | tags | [admin, developer, user]`
  - [ ] expansion: → `tags#0`, `tags#1`, `tags#2` predicates
  - [ ] nesting: error on nested lists/objects

- [ ] **S-6** Enhanced file I/O and CLI polish - 1d
  - [ ] support: reading from file paths (not just stdin)
  - [ ] progress: indicators for large files
  - [ ] error: enhanced error reporting with file context

### **v0.3 LANGUAGE BINDINGS & ECOSYSTEM (6-8 weeks)**

#### **Core FFI & WASM**
- [ ] **L-1** C FFI interface - 3d
  - [ ] crate: `tt-ffi` with C-compatible API
  - [ ] bindings: parse_line, to_string, error handling
  - [ ] build: cdylib target, header generation
  - [ ] test: C integration test suite

- [ ] **L-2** WASM builds - 2d
  - [ ] target: `wasm32-unknown-unknown` and `wasm32-wasi`
  - [ ] bindings: wasm-pack integration for web/node
  - [ ] demo: browser playground at triplettes.dev/play
  - [ ] optimize: size with wee_alloc, opt-level="z"

- [ ] **L-3** Language-specific packages - 5d
  - [ ] Python: ctypes wrapper + wheel building
  - [ ] Node.js: native addon with N-API
  - [ ] Go: CGO bindings with proper Go error handling
  - [ ] TypeScript: definitions and npm packaging

#### **Self-Update Infrastructure**
- [ ] **L-4** Cargo-dist release automation - 1d
  - [ ] setup: GitHub releases with platform binaries
  - [ ] assets: tar/zip + checksums.json + signatures
  - [ ] targets: mac/linux/windows on x86/arm

- [ ] **L-5** Self-update command - 1d
  - [ ] dependency: self_update crate with rustls
  - [ ] command: `tt self-update` with SHA-256 verification
  - [ ] feature-gate: opt-in via cargo feature flag
  - [ ] security: Sigstore/cosign signature verification

### **v0.4 PERFORMANCE & BENCHMARKING (4-5 weeks)**

#### **LLM Token Optimization**
- [ ] **P-1** Comprehensive token benchmarking - 2d
  - [ ] harness: tiktoken-rs integration for exact OpenAI token counts
  - [ ] datasets: tiny/config-med/logs-large/deep-nest across TT/JSON/YAML
  - [ ] analysis: cost savings per model (GPT-4o, Claude, etc.)
  - [ ] ci: regression detection for token count increases

- [ ] **P-2** LLM generation accuracy testing - 2d
  - [ ] eval: "can GPT write valid Triplettes?" success rate
  - [ ] prompt: JSON → TT conversion with 50-100 test cases
  - [ ] measure: syntax validity, semantic correctness
  - [ ] optimize: prompt engineering for higher success rates

- [ ] **P-3** Performance optimization passes - 3d
  - [ ] profile: flamegraph analysis on large files
  - [ ] optimize: SIMD memchr for pipe splitting (15-20% win)
  - [ ] optimize: arena allocation for small strings
  - [ ] benchmark: criterion harness vs JSON/YAML parsers

#### **Binary Size & Memory Optimization**
- [ ] **P-4** Advanced size tracking - 1d
  - [ ] tools: cargo-bloat top-20 symbol analysis
  - [ ] metrics: LLVM IR line count (generics explosion detection)
  - [ ] targets: <500KB CLI binary, <100KB core library
  - [ ] ci: per-symbol bloat analysis in PR comments

- [ ] **P-5** Memory profiling integration - 1d
  - [ ] tools: valgrind massif or jemalloc stats
  - [ ] target: O(1) memory usage regardless of input size
  - [ ] benchmark: peak RSS on large file processing
  - [ ] optimize: zero-copy parsing where possible

### **v0.5 QUERY & SCHEMA SYSTEMS (6-8 weeks)**

#### **TQL (Triplettes Query Language) MVP**
- [ ] **Q-1** Design TQL syntax - 2d
  - [ ] grammar: SQL-like SELECT/WHERE/GROUP BY operations
  - [ ] grammar: JMES-like dot notation (.user.name)
  - [ ] operations: filter, map, reduce, group, sort
  - [ ] examples: practical queries for common use cases

- [ ] **Q-2** Streaming query engine - 5d
  - [ ] parser: TQL → AST → execution plan
  - [ ] executor: streaming operations (don't load full file)
  - [ ] commands: `tt select`, `tt where`, `tt group`
  - [ ] performance: >1M triples/sec processing

- [ ] **Q-3** JQ-style operations - 3d
  - [ ] command: `tt jq` with familiar jq-like syntax
  - [ ] operations: path selection, filtering, transformation
  - [ ] output: JSON, YAML, or Triplettes format
  - [ ] compatibility: migration guide from jq/yq

#### **Schema System (TTS)**
- [ ] **Q-4** Schema definition language - 3d
  - [ ] syntax: type definitions, constraints, validation rules
  - [ ] import: JSON Schema → TTS conversion
  - [ ] validation: runtime type checking and constraint enforcement
  - [ ] errors: detailed validation error messages

- [ ] **Q-5** Code generation - 4d
  - [ ] target: Rust structs with derive(Serialize, Deserialize)
  - [ ] target: TypeScript interfaces
  - [ ] target: Go structs with json tags
  - [ ] command: `cargo tt-gen --lang=rust,go,ts`

### **v0.6 DEVELOPER EXPERIENCE (4-6 weeks)**

#### **IDE Integration**
- [ ] **I-1** Language Server Protocol (LSP) - 4d
  - [ ] features: syntax highlighting, error diagnostics
  - [ ] features: hover documentation, completion
  - [ ] features: formatting, duplicate key detection
  - [ ] protocol: incremental parsing for large files

- [ ] **I-2** Editor extensions - 3d
  - [ ] VS Code: syntax highlighting + LSP integration
  - [ ] JetBrains: IntelliJ plugin with similar features
  - [ ] Vim/Neovim: tree-sitter grammar + LSP
  - [ ] publish: to respective extension marketplaces

- [ ] **I-3** Tree-sitter grammar - 2d
  - [ ] file: `tree-sitter-triplettes` repository
  - [ ] grammar: complete syntax highlighting support
  - [ ] integration: GitHub syntax highlighting
  - [ ] test: comprehensive parsing test suite

#### **Migration & Conversion Tools**
- [ ] **I-4** Format conversion suite - 3d
  - [ ] command: `tt convert yaml→dsl` with heuristic mapping
  - [ ] command: `tt convert json→tt` with structure preservation
  - [ ] command: `tt diff` for semantic comparison
  - [ ] heuristics: preserve comments, detect config patterns

- [ ] **I-5** Validation & linting - 2d
  - [ ] rules: duplicate keys, type mismatches, style issues
  - [ ] command: `tt lint` with configurable rules
  - [ ] integration: pre-commit hooks, CI validation
  - [ ] fixes: auto-fix common issues where safe

### **v0.7 SECURITY & INTEGRITY (3-4 weeks)**

#### **Cryptographic Features**
- [ ] **C-1** Block-level integrity - 2d
  - [ ] format: optional SHA-256 trailers `>>#digest=...`
  - [ ] command: `tt verify` for integrity checking
  - [ ] streaming: verify blocks as they're processed
  - [ ] use-case: audit logs, tamper detection

- [ ] **C-2** Signed releases - 1d
  - [ ] integration: Sigstore cosign for release artifacts
  - [ ] verification: `tt --verify-signature` self-check
  - [ ] policy: SLSA provenance attestation
  - [ ] documentation: supply chain security practices

#### **Fuzzing & Security Testing**
- [ ] **C-3** Comprehensive fuzz testing - 2d
  - [ ] harness: cargo-fuzz on parse_line, Normalizer
  - [ ] targets: malicious inputs, edge cases, memory safety
  - [ ] ci: continuous fuzzing with OSS-Fuzz integration
  - [ ] corpus: seed with real-world examples

- [ ] **C-4** Security audit & hardening - 1d
  - [ ] review: dependency audit, minimal attack surface
  - [ ] testing: malformed input handling, DoS resistance
  - [ ] documentation: security policy, responsible disclosure
  - [ ] compliance: memory safety guarantees, no unsafe code

### **v0.8 PRODUCTION FEATURES (6-8 weeks)**

#### **Storage & Compression**
- [ ] **S-7** Compression analysis - 2d
  - [ ] benchmark: zstd --long -19 vs gzip vs brotli
  - [ ] format: compressed triple streams with headers
  - [ ] command: `tt compress`, `tt decompress`
  - [ ] analysis: compression ratios on real datasets

- [ ] **S-8** Columnar storage prototype - 5d
  - [ ] design: subject/predicate dictionary encoding
  - [ ] format: Arrow integration for analytics
  - [ ] performance: TB-scale data processing
  - [ ] query: integration with TQL for fast analytics

#### **Network & API Integration**
- [ ] **S-9** HTTP/gRPC APIs - 4d
  - [ ] server: streaming triple processing service
  - [ ] endpoints: parse, validate, query, transform
  - [ ] format: Protocol Buffers schema for triples
  - [ ] deployment: Docker images, Kubernetes manifests

- [ ] **S-10** Data connectors - 3d
  - [ ] inputs: JSON/YAML/CSV readers with auto-conversion
  - [ ] outputs: database drivers (PostgreSQL, MongoDB)
  - [ ] streaming: Kafka/Redis producers and consumers
  - [ ] command: `tt connect --input kafka --output postgres`

### **v0.9 ECOSYSTEM & GOVERNANCE (4-6 weeks)**

#### **Community Infrastructure**
- [ ] **G-1** RFC process - 1d
  - [ ] template: design document format
  - [ ] process: review window, consensus building
  - [ ] repository: dedicated RFCs repository
  - [ ] examples: first RFCs for v2.0 features

- [ ] **G-2** Governance structure - 1d
  - [ ] committee: lightweight steering committee
  - [ ] process: decision making, conflict resolution
  - [ ] documentation: governance model, contributor guide
  - [ ] legal: trademark, licensing clarifications

#### **Marketing & Adoption**
- [ ] **G-3** Online playground - 3d
  - [ ] site: triplettes.dev/play with WASM integration
  - [ ] features: real-time parsing, format conversion
  - [ ] examples: interactive tutorials, use case demos
  - [ ] sharing: permalink generation for examples

- [ ] **G-4** Content & outreach - 4d
  - [ ] blog: "Parsing 10GB logs in 3 mins with Triplettes"
  - [ ] blog: "LLM token optimization: 28% savings vs YAML"
  - [ ] talks: conference presentations, meetup demos
  - [ ] community: monthly calls, Discord/Slack

#### **LLM Deep Integration**
- [ ] **G-5** AI tooling optimization - 3d
  - [ ] prompt: fine-tuned examples for better generation
  - [ ] schema: function-call integration (subject/predicate→params)
  - [ ] agents: auto-expansion agents for complex formats
  - [ ] benchmark: accuracy and efficiency metrics

### **v1.0 PRODUCTION RELEASE (2-3 weeks)**

#### **Release Preparation**
- [ ] **R-1** Feature freeze & code cleanup - 1w
  - [ ] complete: all planned features implemented
  - [ ] cleanup: zero TODO comments, 100% clippy clean
  - [ ] documentation: complete API docs, examples
  - [ ] testing: comprehensive test coverage >95%

- [ ] **R-2** Cross-platform validation - 1w
  - [ ] testing: full test suite on {mac,win,linux} × {x86,arm}
  - [ ] performance: baseline metrics established
  - [ ] compatibility: no-std, WASM, embedded targets
  - [ ] packaging: all language bindings working

- [ ] **R-3** Release engineering - ½w
  - [ ] versioning: semantic versioning policy
  - [ ] changelog: comprehensive release notes
  - [ ] packaging: crates.io, npm, PyPI, Go modules
  - [ ] announcement: blog post, social media, HN/Reddit

---

## 📊 **MEASUREMENT & SUCCESS CRITERIA**

### **Quality Gates**
- **Code Quality**: Zero clippy warnings, 100% rustfmt compliance
- **Test Coverage**: >95% line coverage, property tests pass 10k iterations
- **Performance**: Parse >50k triples/sec, <500KB binary size
- **Security**: Zero cargo audit findings, fuzzing finds no crashes

### **Adoption Metrics**
- **Downloads**: Track crates.io downloads, package manager installs
- **Usage**: GitHub repositories using .tt files
- **Community**: Contributors, stars, issues/PRs, Discord members
- **Language Support**: Working bindings for 5+ languages

### **Technical Benchmarks**
- **Token Efficiency**: 20-30% fewer tokens than JSON for LLM prompts
- **Parse Speed**: Faster than serde_json on flat data
- **Memory Usage**: O(1) parsing regardless of input size
- **Binary Size**: CLI under 500KB, core library under 100KB

---

## 🎯 **FOCUS AREAS BY PHASE**

**Now (v0.1.1)**: Quality infrastructure, testing, CI/CD  
**Next (v0.2)**: Spec hardening, EBNF, advanced DSL features  
**Soon (v0.3)**: Language bindings, self-update, ecosystem  
**Later (v0.4+)**: Performance optimization, query systems, production features

**Critical Path**: Spec hardening + language bindings unlock external contributors. TQL prototype shapes query semantics before they ossify.

---

**Last Updated**: T0+3d by QualityEngineer  
**Next Update**: After testing infrastructure completion  
**Current**: Ready for testing infrastructure implementation