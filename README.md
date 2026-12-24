# `net-runtime-rs`

A cross-platform userspace Rust networking and runtime stack built from scratch—no Tokio, no third-party QUIC stack—organized as a Cargo workspace of standalone crates.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│  Layer 3: QUIC-lite Transport + Multiplexed RPC             │
│  • Zero-copy wire framing, SACK, RTT/PTO loss detection     │
│  • Independent streams (no HoL blocking) + flow control     │
│  • Pluggable congestion control (NewReno → CUBIC/BBR-lite)  │
│  • Deterministic virtual network simulator                  │
├─────────────────────────────────────────────────────────────┤
│  Layer 2: Work-Stealing Async Runtime                       │
│  • Multi-threaded executor (Chase-Lev work-stealing deques) │
│  • Cross-platform I/O reactor (IOCP / epoll / kqueue)       │
│  • O(1) hierarchical hashed timing wheel                    │
├─────────────────────────────────────────────────────────────┤
│  Layer 1: Lock-Free Ring Buffers (`crates/ringbuf`)         │
│  • Cache-line-padded SPSC & MPMC bounded queues             │
│  • Acquire/Release atomics, batch push/pop, zero-alloc      │
│  • Verified with Miri (UB) + Loom (thread interleavings)    │
└─────────────────────────────────────────────────────────────┘
```

## Workspace Layout

```text
net-runtime-rs/
├── Cargo.toml           # Workspace root
├── PROJECT_PLAN.md      # Full 4-phase roadmap
├── DESIGN.md            # Architecture, memory layout, and tradeoff notes
├── review.md            # Stage-by-stage implementation & verification notes
├── crates/
│   ├── ringbuf/         # Phase 1: Lock-free bounded SPSC & MPMC queues
│   ├── runtime/         # Phase 2: Work-stealing async executor, reactor, timer wheel
│   ├── transport/       # Phase 3–4: QUIC-lite reliable UDP transport + virtual net sim
│   └── rpc/             # Phase 4: Multiplexed RPC layer
└── benches/             # End-to-end Criterion benchmarks
```

## Current Status

- **Phase 1 — `crates/ringbuf` (In Progress)**
  - [x] Stage 0: Workspace & `cfg(loom)` setup
  - [x] Stage 1: `CachePadded<T>` (`#[repr(align(64))]`) and `std`/`loom` concurrency shim (`src/sync.rs`) — verified with `cargo test`, Miri, and Loom
  - [ ] Stage 2: Core bounded SPSC ring buffer
  - [ ] Stage 3: SPSC verification (unit tests, Miri, Loom)
  - [ ] Stage 4: SPSC batch push/pop
  - [ ] Stage 5: Bounded MPMC (Vyukov queue) + verification
  - [ ] Stage 6: Criterion benchmarks & `DESIGN.md` updates
- **Phase 2 — `crates/runtime`:** Planned
- **Phase 3 — `crates/transport`:** Planned
- **Phase 4 — `crates/rpc` & End-to-End Benchmarks:** Planned

## Running Tests & Verification

Prerequisites: Rust (`stable` and `nightly` with the `miri` component).

```bash
# Unit tests
cargo test -p ringbuf

# Undefined behavior & Stacked Borrows checks (Miri)
cargo +nightly miri test -p ringbuf

# Exhaustive concurrency interleaving checks (Loom)
RUSTFLAGS="--cfg loom" cargo test -p ringbuf --lib
```

*(On Windows PowerShell, set `$env:RUSTFLAGS="--cfg loom"` before running the Loom command, and `Remove-Item Env:RUSTFLAGS` afterwards.)*

## Documentation

- [PROJECT_PLAN.md](PROJECT_PLAN.md) — Phased build plan and milestones
- [DESIGN.md](DESIGN.md) — Memory layout, concurrency invariants, and tradeoffs
- [review.md](review.md) — Plain-English stage-by-stage review and verification log

## License

Dual-licensed under MIT or Apache-2.0, at your option.
