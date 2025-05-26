# Triplettes Performance Optimization Guide

## How to hunt down (and beat) serde_json in raw throughput

**tl;dr** serde_json's speed comes from zero-copy slices, a single forward scan with memchr, SIMD for UTF-8, and no string allocations until absolutely necessary.
You can claw those wins back for Triplettes – the format is simpler than JSON, so the headroom is there.

---

## 1. Pin-point the current bottlenecks

| Hot path today | Why it's slow | Immediate probe |
|----------------|---------------|-----------------|
| `line.splitn(3, '|')` | splitn walks the whole string & allocs 3 new &strs | Use memchr for direct split |
| unescape() copying into a String for every line | unnecessary when there are no backslashes | add counter: how many lines actually contain "\" ? |
| Value::Str(String) always allocs | heap churn & cache misses | measure with -Zmeasureme / DHAT |

---

## 2. Low-risk micro-optimisations (couple of evenings)

### 2.1. memchr delimiter scan

```rust
use memchr::memchr;

pub fn split_three(line: &str) -> Option<(&str,&str,&str)> {
    let bytes = line.as_bytes();
    let p1 = memchr(b'|', bytes)?;
    let p2 = memchr(b'|', &bytes[p1+1..])? + p1 + 1;
    Some((&line[..p1], &line[p1+1..p2], &line[p2+1..]))
}
```

No interim iterator, no &str allocs.

### 2.2. Lazy unescape
- Fast-path: return input slice if it has no '\'. (memchr again).
- Only allocate when escape found.

### 2.3. Borrow-first value
Keep Value::Borrowed(&'a str) variant; only promote to owned if caller asks.

### 2.4. Pre-hashed predicates
If same predicate appears millions of times (name, id) store an interned u32 symbol. Use fxhash (1-cycle) or ahash.

### 2.5. SIMD UTF-8 check (optional)
Use simdutf8 crate to validate/skip quickly; JSON uses it internally.

---

## 3. Structural wins (bigger refactor)

| Upgrade | Effort | Expected gain |
|---------|--------|---------------|
| Arena allocator (bumpalo) for per-file parse | medium | -20% alloc time |
| Streaming iterator API – avoid building Triple vec, hand back each triple | medium-high | memory x4 ↓, latency ↓ |
| #[inline(always)] small helpers + black_box in benches | low | 3-5% |
| SIMD byte-class table (four-way nibble lookup) for the delimiters & escapes in one pass | high | up to 1.5-2× |

---

## 4. Compiler / build flags

```toml
[profile.release]
lto = "fat"
codegen-units = 1
opt-level = 3
panic = "abort"
```

At runtime: `RUSTFLAGS="-C target-cpu=native -C target-feature=+sse4.2"` or embed in .cargo/config.toml.

---

## 5. Validate each step

1. Micro-bench just split_three() with Criterion.
2. Track MiB/s not µs-per-line; normalise for different input sizes.
3. Use heaptrack / DHAT to ensure allocation drops.

---

## 6. When to stop?

If you land within ~1.2× JSON parse speed you're functionally faster in the real world once LLM token savings and easier generation are factored in. Further gains likely yield diminishing returns vs. engineering time.

---

## Crates you'll likely pull in

| Crate | What it gives |
|-------|---------------|
| memchr | zero-copy delimiter scan |
| bumpalo / typed-arena | cheap scoped allocs |
| simdutf8 | branch-free UTF-8 validation |
| ahash / fxhash | very fast lookup tables |
| once_cell | cheap static encoder initialisation |
| criterion + iai-callgrind | combined time & instruction counts |

---

## Quick success path

1. Replace splitn with the 12-line memchr splitter — should halve parse_tiny.
2. Add lazy-escape branch – kills 80% of String allocs in normal data.
3. Re-run Criterion; if Triplettes beats JSON on tiny and flat logs you're done for v1.

Give it a spin and watch that µs drop. 💨

---

## Extra micro-seconds hiding in the weeds

| Tactic | Why it helps | How to wire it in |
|--------|-------------|-------------------|
| Map-once, stream forever | Memory‐map the file (or stdin buffer) with memmap2. Your parser then walks a raw slice – no copies, no read_line() overhead. | `[dependencies]`<br>`memmap2 = "0.9"`<br><br>`let mmap = unsafe { Mmap::map(&file)? };`<br>`for triple in parse_iter(&mmap) { … }` |
| Branch-free delimiter scan | Replace the two memchr calls with a single 16-byte SIMD nibble mask (avx2) a la simdjson. One pass finds both '\|' positions and the first '\\'. | |
| Cold-path segregation | Annotate unlikely error branches: #[cold] #[inline(never)] fn parse_error(…). Keeps hot I-cache pristine. | Wrap every Err(…) construction. |
| Inline "static" predicates | 80% of parses hit the same handful of predicates. Intern them once: static INTERN: phf::Map<&'static str,u32> = phf_map!{…}; → store u32, stringify only on printing. | Crates: phf, phf_codegen. |
| Bump arena for Value::Str | Heap allocations dominate medium benchmark. Allocate one big Bump per file, hand out &'a str slices inside it. | bumpalo::Bump and add Borrowed(&'a str) variant to Value. |
| SIMD atoi / atof | Parsing numbers with from_str is slow. atoi_simd and fast-float convert 4–8 chars at a time. | `atoi_simd = "0.15"`<br>`fast-float = "0.2"` |
| Prefetch next line | Inside the while-loop: core::arch::x86_64::_mm_prefetch(ptr.add(64) as *const i8, _MM_HINT_T0); – hides DRAM latency on large files. | |
| Thread-chunk parallelism | If the input is > 1 MiB, split by memchr(b'\n') into N chunks and feed a Rayon par_iter. Speed-up ~1.7× on 4c laptop, 3× on 8c desktop. | rayon = "1.8"; be careful to align on newline to keep triples intact. |
| Turn off debug_assert! in release | Add debug-assertions = false to [profile.release]. Removes bound checks you already validate manually. | |
| Link-time pre-inlining | -Clinker-plugin-lto (or clang -O3 -march=native). Works even better when you use AVX2 intrinsics. | |
| Keep CPU turbo alive | Bench with taskset -c 0 and RUSTFLAGS='-C target-cpu=native' so Criterion results aren't skewed by frequency scaling. | |

---

## Quick order of attack (lowest risk ⇒ highest pay-off)

1. Arena bump + borrowed strings → often a double-digit win alone.
2. SIMD atoi / fast-float → drops number coercion from ~30 ns → 8 ns.
3. Single-pass SIMD delimiter scanner → shaves another 5-10%.
4. Rayon chunking → scales linearly; only enable for big files.

Stop once Triplettes edges past serde_json on medium dataset; the rest will be gravy.

---

## Sanity guard

After each optimisation:

```bash
cargo criterion --bench parse_medium
cargo valgrind --tool=massif target/release/tt-core-parser bench_data/big.tt
```

Make sure memory hasn't crept up and output is byte-for-byte identical (cargo insta test snapshots help).

Enjoy the extra micro-seconds. 🚀

---

## Extra-spicy tricks Rust gives you once the low-hanging fruit is gone

| Idea | Why it's fast | How to wire it in (one-liner style) |
|------|--------------|-------------------------------------|
| Swap the global allocator | jemalloc / mimalloc / snmalloc beat system on tiny, short-lived allocations. | `#[global_allocator] static A: mimalloc::MiMalloc = mimalloc::MiMalloc;` |
| SmallVec / ArrayVec for Tiny Vecs | 0–4-item vectors never hit the heap. | `subject_parts: SmallVec<[&'a str; 3]>` |
| MaybeUninit manual struct build | Skip default-init cost when you know you overwrite every field. | `let mut t = MaybeUninit::<Triple>::uninit();`<br>`// write fields …`<br>`let triple = unsafe { t.assume_init() };` |
| Const-eval pre-computations | Generate delimiter lookup tables or hash seeds at compile time – zero runtime cost. | `const LUT: [u8; 256] = build_lut();` |
| Link-time PGO | Profile real workloads, then re-compile with the collected .profdata – LLVM moves hot paths into contiguous pages. | `RUSTFLAGS="-Cprofile-generate"` ➜ run ➜ `-Cprofile-use=perf.profdata` |
| #[target_feature(enable = "avx2")] hot loop | Lets you keep the rest portable but compile one file with AVX2 intrinsics for the SIMD delimiter scan. | put attribute on unsafe fn scan() |
| Inline TLS arena (thread_local!) | One bump arena per thread → zero contention, survives recursive parses. | `thread_local! { static ARENA: RefCell<Bump> = … }` |
| zeroize::Zeroizing free list | Re-use large String/Vec buffers without realloc – keeps cache hot and allocator cold. | `let mut buf = BUF.with(|b| b.borrow_mut().get_or_default());` |
| no-std + wee_alloc for WASM | Makes the same core run in the browser at 1–2 MB .wasm size. | wasm32-unknown-unknown target + wee_alloc global allocator. |
| Monomorphisation curtains | Write inner parse loop as generic over impl Escaper, compile two monomorphs: NoEscape and WithEscape → the escape-free fast path loses every if. | `fn parse_inner<E: Escaper>(…)` |
| Tower of inline consts | inline const { … } lets you compute bitmasks right next to the code – compiler folds them. | `let MASK: u64 = inline const { (1u64<<b'\|') | (1u64<<b'\\') };` |
| Crossbeam deque + Rayon | Chunked parallel parse with work-stealing (better than simple par_iter when line sizes vary). | crossbeam_deque::Injector feeding Rayon. |
| Compile-time generated DFA | Use regex-automata to compile an unrolled DFA for numeric tokens; it's as fast as hand-written C and totally branchless. | `dfa::dense::Builder::new().build(r"^-?\d+(\.\d+)?$")` |
| std::intrinsics::likely/unlikely | Tell LLVM the happy path: escapes absent, pipes present. | `if unlikely(has_backslash) { … }` |

**🗒 Rule of thumb** — measure after each bullet; many give single-digit percent wins, a few can surprise you (arena + target_feature often the big ones).

Layer what's worth the complexity, keep the rest in your back pocket for v1.1 when you really need another 5 µs.