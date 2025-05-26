# tt-stream Crate Improvement Tasks

Below are actionable tasks to address the issues and opportunities identified in the deep code review of the `tt-stream` crate.

## Action Items

- [ ] [A] API & Naming: Document or adjust comment-skipping logic in `TripleStream::read_meaningful_line` (currently skips only lines starting with `@`; consider supporting `#` or clearly document behavior).
- [ ] [B] Memory Optimization: Refactor `TripleStream::read_meaningful_line` to use `core::mem::take(&mut self.buffer)` and avoid extra allocation/clone.
- [ ] [C] Ring Buffer Auto-Growth: Enhance `RawTripleStream::fill_buf` to grow the ring buffer (e.g. doubling capacity) when a single line exceeds `capacity - 1`, or emit a `LineTooLong` error.
- [ ] [D] find_newline Wrap Logic: Cache the first `memchr` result in the wrapped-case loop to avoid redundant searches.
- [ ] [E] Logging & Debug Hooks: Add `log::trace!` (behind a feature flag) to emit ring-buffer start/end indices for diagnostic purposes.
- [ ] [F] Documentation: Update public API docs to explicitly mention that whitespace-only lines and lines starting with `@` are skipped during streaming.
- [ ] [G] Concurrency & Robustness Tests: Add property-based tests (e.g., with `proptest`) simulating random chunk boundaries to ensure identical output under partial reads.

---

*Status: To Do* 