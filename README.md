# Triplettes 🚀

> A stateless, streaming-safe data format for AI agents with a human-friendly authoring DSL.

[![GitHub Workflow Status](https://img.shields.io/github/actions/workflow/status/triplettes/triplettes/ci.yml?branch=main&style=flat-square)](https://github.com/triplettes/triplettes/actions)
[![License](https://img.shields.io/badge/license-Apache%202.0-blue?style=flat-square)](LICENSE)
[![Cargo Version](https://img.shields.io/crates/v/tt-core?style=flat-square)](https://crates.io/crates/tt-core)
[![Docs.rs](https://img.shields.io/docsrs/tt-core?style=flat-square)](https://docs.rs/tt-core)

## What is Triplettes?

Triplettes is a subject | predicate | object data format with two complementary layers:

1. **Core**: A stateless, line-oriented format that's perfect for streaming, with zero memory overhead.
2. **DSL**: An author-friendly syntax with shorthand features that compiles to Core.

It's designed for AI agents, log systems, configuration, and any application where you want JSON-level expressivity without the parsing complexity.

**Core Principles**:
- **One triple = one line** - Perfect for streaming applications
- **No state between lines** - Random seek and partial reads work reliably
- **Single-pass normalization** - DSL features are purely syntactic sugar

## Key Features

- 🌊 **Stream-safe**: Every line is independent - parse with O(1) memory.
- 🚀 **No-std compatible**: Core parser runs anywhere, including embedded devices and WASM.
- 📝 **Human-editable**: Clean, readable syntax with minimal punctuation.
- 🔄 **Token-efficient**: 7-20% fewer tokens than JSON in LLM prompts/responses.
- 🛠️ **DSL sugar**: Convenient authoring shortcuts that normalize to Core.
- 🏗️ **Config-friendly**: Root-subject shorthand for clean, terse configuration files.
- 🧩 **Tasteful macros**: Small, focused macros for error handling, testing, and string operations.

## Getting Started

### Installation

```bash
# From source (crates.io release coming soon)
git clone https://github.com/triplettes/triplettes
cd triplettes
cargo install --path crates/tt-cli
```

### Basic Usage

```bash
# Parse a Core file (validate syntax)
tt parse-core input.tt

# Normalize a DSL file to Core
tt norm input.ttdsl > output.tt

# Use config-file mode with custom root subject
tt norm --root app.settings input.conf > output.tt

# Enforce pipe-only delimiter in config mode (reject = sign)
tt norm --root app.settings --strict-pipe input.conf > output.tt
```

## Format Examples

### Core Triple Format

Every line is a self-contained triple:

```
user:42 | name | "Ada Lovelace"
user:42 | email | "ada@example.com" 
user:42 | age | i(28)
user:42 | active | true
```

### DSL Author Mode

With convenient shorthands:

```
# Subject memory (ditto token) - IMPLEMENTED ✅
user:42 | name | "Ada Lovelace"
_ | email | "ada@example.com"  # _ expands to user:42
_ | age | i(28)                # _ expands to user:42

# Predicate memory (ditto token) - IMPLEMENTED ✅
user:42 | name | "Ada Lovelace"
user:43 | / | "Bob Smith"      # / expands to name

# Tuples - PLANNED for v0.2
user.[alice bob charlie] | role | admin  # expands to 3 triples

# Lists - PLANNED for v0.2
user:42 | tags | [admin, developer, user]  # expands to 3 triples with #0, #1, #2
```

### Config-File Mode - IMPLEMENTED ✅

Terse, config-friendly format with implied root subject:

```
# Header directive for root subject
@root app.settings

# Implicit subject 'app.settings' from directive
host | localhost        # becomes app.settings | host | localhost
port | 8080             # becomes app.settings | port | 8080

# Supports both | and = delimiters
debug = true            # becomes app.settings | debug | true
mode = production       # becomes app.settings | mode | production

# Normal triples still work in the same file
user:42 | name | Alice  # unchanged, explicit subject
```

You can also set the root subject via CLI:

```bash
# Set root subject via command line
tt norm --root database.config input.conf
```

## Command Reference

```
USAGE:
    tt <SUBCOMMAND>

SUBCOMMANDS:
    parse-core    Parse and validate Core format
    norm          Normalize DSL to Core format
    
OPTIONS:
    -h, --help       Print help
    -V, --version    Print version
```

### Normalize Command

```
USAGE:
    tt norm [OPTIONS] <INPUT>

ARGS:
    <INPUT>    Input file (or - for stdin)

OPTIONS:
    --root <SUBJECT>    Root subject for config shorthand [default: config]
    --strict-pipe       Only accept | as delimiter in config shorthand
```

### Library Usage

#### Core Parser

```rust
use tt_core::{parse_line, to_string, Triple, Value};

// Parse a triple with automatic type coercion
let triple = parse_line("user | age | 42").unwrap();
assert_eq!(triple.subject, "user");
assert_eq!(triple.predicate, "age");
assert_eq!(triple.object, Value::Int(42));  // Automatically coerced to integer

// Parse with explicit type wrapper
let triple = parse_line("user | score | i(100)").unwrap();
assert_eq!(triple.object, Value::Int(100));

// Convert back to string
let text = to_string(&triple);
assert_eq!(text, "user | age | 42");
```
</edits>

#### DSL Normalizer

```rust
use tt_dsl::Normalizer;
use tt_core::{Triple, Value};

// Create normalizer with custom root subject
let mut normalizer = Normalizer::with_root("app.settings");

// Normalize DSL syntax to Core triples
let triple = normalizer.norm_line("port = 8080").unwrap();
assert_eq!(triple.subject, "app.settings");
assert_eq!(triple.predicate, "port");
assert_eq!(triple.object, Value::Str("8080".into()));

// Ditto tokens work too
let triple1 = normalizer.norm_line("user | name | Alice").unwrap();
let triple2 = normalizer.norm_line("_ | email | alice@example.com").unwrap();
assert_eq!(triple2.subject, "user");  // _ expanded to "user"
```

#### Custom Configuration

```rust
use tt_dsl::Normalizer;

// Create normalizer with strict pipe mode
let mut normalizer = Normalizer::with_options("app.settings", true);

// With strict_pipe=true, = delimiter will be rejected
assert!(normalizer.norm_line("debug = true").is_err());

// But | delimiter still works
let triple = normalizer.norm_line("host | localhost").unwrap();
assert_eq!(triple.subject, "app.settings");
assert_eq!(triple.predicate, "host");
assert_eq!(triple.object, tt_core::Value::Str("localhost".into()));
```

## Specification

See [SPEC.md](SPEC.md) for the formal specification.

## Macro Strategy

See [MACROS.md](MACROS.md) for details on our macro usage and organization.

## Implementation Status

### ✅ Completed (v0.1)
- **Core Parser**: Stateless triple parsing with escape handling (`\\`, `\|`, `\n`)
- **Value Coercion**: Automatic type detection for integers, floats, booleans, null
- **Wrapped Types**: Explicit type annotation (`i(42)`, `f(3.14)`, `b(true)`)
- **Error Granularity**: Specific error types for precise diagnostics
- **Ditto Tokens**: Subject (`_`) and predicate (`/`) expansion
- **Config Shorthand**: Root-subject mode (`key | value` → `root | key | value`)
- **CLI Interface**: Parse and normalize commands with options
- **Comprehensive Testing**: Unit, integration, and property tests

### 🚧 In Progress (v0.2)
- **Quality Tooling**: Linting, formatting, security, and testing infrastructure
- **Advanced DSL**: Subject/predicate tuples and inline lists
- **File I/O**: Reading from files (currently stdin-only)

### 📋 Planned (v0.3+)
- **Schema System (TTS)**: Type validation and code generation
- **Query Language (TQL)**: SELECT/WHERE/GROUP BY operations
- **Language Bindings**: TypeScript, Python, Go
- **Binary Format**: TripPack (CBOR) with Arrow integration

## Architecture

Triplettes follows a modular architecture with focused components:

```
crates/
├── tt-core/           # Stateless parser/serializer ✅
│   ├── parse/         # Parsing with escape handling ✅
│   ├── value/         # Type coercion system ✅
│   ├── error/         # Granular error types ✅
│   └── macros/        # Utility macros by category ✅
├── tt-dsl/            # Author-mode syntax sugar ✅
│   ├── features/      # Feature-specific modules ✅
│   │   ├── config/    # Root subject configuration ✅
│   │   └── transform/ # Ditto and shorthand transforms ✅
│   ├── tuples.rs      # Subject/predicate expansion (stub)
│   ├── lists.rs       # Inline list expansion (stub)
│   └── normalizer.rs  # Main DSL normalizer API ✅
└── tt-cli/            # Command-line interface ✅
    └── commands/      # Parse and normalize commands ✅
```

## License

Apache 2.0 or MIT, at your option.

## Contributing

Contributions welcome! See [CONTRIBUTING.md](CONTRIBUTING.md) for details.