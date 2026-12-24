# Phase 1 (`crates/ringbuf`) — Stage-by-Stage Review

This document tracks what we have built, why each piece exists, and what has been verified at each stage.

---

## Stage 0 — Project Setup & Loom Configuration

**Files:** `crates/ringbuf/Cargo.toml`, `crates/ringbuf/src/lib.rs`

### What was done
- Added `loom` as a dev-dependency **only** when `cfg(loom)` is enabled (`[target.'cfg(loom)'.dev-dependencies]`).
- Configured `[lints.rust.unexpected_cfgs]` so the compiler recognizes `cfg(loom)` as an intentional flag instead of warning about it.
- Wired up the initial internal modules (`cache_padded` and `sync`) in `src/lib.rs`.

### Why it matters
- Normal builds and benchmarks stay **zero-dependency**—Loom is only compiled when we explicitly run concurrency model-checking tests.

### Status
- Complete.

---

## Stage 1 — Concurrency Building Blocks (`CachePadded` & `sync` Shim)

**Files:** `crates/ringbuf/src/cache_padded.rs`, `crates/ringbuf/src/sync.rs`

### 1. `CachePadded<T>` (`src/cache_padded.rs`)
- **What was done:**
  - Built a wrapper struct `CachePadded<T>` with `#[repr(align(64))]`, a `const fn new`, and `Deref` / `DerefMut` implementations so it behaves transparently like the wrapped value.
  - Wrote 4 unit tests verifying 64-byte alignment, 64-byte size, at least 64 bytes of separation between adjacent fields, and `Deref` / `DerefMut` access.
- **Why it matters (in simple terms):**
  - CPU cores move memory around in 64-byte chunks called **cache lines**.
  - If two threads frequently update two different variables that happen to sit in the same 64-byte chunk (for example, the producer's `head` and the consumer's `tail`), the CPU cores constantly fight over that cache line—this is called **false sharing**.
  - Aligning each hot atomic to 64 bytes guarantees they live on separate cache lines.

### 2. `std` / `loom` Shim (`src/sync.rs`)
- **What was done:**
  - Created a single internal `sync` module that exports `Arc`, `AtomicUsize`, `AtomicBool`, `Ordering`, and a closure-based `UnsafeCell<T>` (`with` / `with_mut`).
  - Under normal builds (`#[cfg(not(loom))]`), it uses Rust's standard library types and a zero-cost `#[repr(transparent)]` wrapper around `std::cell::UnsafeCell<T>`.
  - Under Loom (`#[cfg(loom)]`), it re-exports Loom's tracked versions with the exact same API.
  - Added two unit tests:
    - `test_unsafe_cell` (`#[cfg(not(loom))]`): checks basic `with_mut` / `with` access.
    - `test_unsafe_cell_thread_safety` (`#[cfg(loom)]`): spawns a writer and a reader thread synchronizing via `Release` / `Acquire` on an `AtomicBool` (yielding with `loom::thread::yield_now()` in the spin-loop) to prove our `UnsafeCell` shim works cleanly under Loom.
- **Why it matters (in simple terms):**
  - Regular multi-threaded tests only see a few random thread schedules, so subtle concurrency bugs can slip through.
  - **Loom** intercepts atomic operations and `UnsafeCell` accesses to systematically explore possible thread interleavings.
  - Putting the `std` vs `loom` switch behind `src/sync.rs` means we write our ring buffer code once and test it under normal Rust, Miri, and Loom without duplicating code.

### Verification Results
- `cargo test -p ringbuf` — **5 passed, 0 failed**
- `cargo +nightly miri test -p ringbuf` — **5 passed, 0 failed** (no undefined behavior)
- `RUSTFLAGS="--cfg loom" cargo test -p ringbuf --lib` — **5 passed, 0 failed**

### Notes / Small Things to Keep in Mind
- You'll see a few unused/dead-code compiler warnings right now because `CachePadded` and `sync` aren't used by the queue yet; they will naturally clear once Stage 2 starts using them.

### Status
- Complete and verified.

---

## Upcoming Stages (Phase 1)

- **Stage 2:** Core SPSC ring buffer (`crates/ringbuf/src/spsc.rs`)
- **Stage 3:** SPSC verification (unit tests → Miri → Loom)
- **Stage 4:** SPSC batch push/pop
- **Stage 5:** Bounded MPMC (Vyukov queue) + verification
- **Stage 6:** Criterion benchmarks & `DESIGN.md` updates
