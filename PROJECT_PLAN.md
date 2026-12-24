# Networking & Runtime Track — Project Plan

## What This Project Is For

Modern high-performance infrastructure (cloud proxies, databases, RPC servers, and real-time backends) relies on three foundational layers:

1. **Lock-free concurrency** to pass data between CPU cores without lock contention.
2. **An async runtime** to schedule thousands of concurrent tasks and handle non-blocking OS network events.
3. **A reliable multiplexed transport protocol** to move data quickly and reliably over unreliable networks without slowing down independent streams.

This project builds all three layers from scratch in **cross-platform userspace Rust**—no Tokio, no RocksDB, no third-party QUIC stack—so every crate is both a standalone piece and a working component of the full system.

---

## Architecture Overview

```text
┌─────────────────────────────────────────────────────────────┐
│  Layer 3: QUIC-lite Transport + Multiplexed RPC  │
│  • Zero-copy wire framing, SACK, RTT/PTO loss detection     │
│  • Independent streams (no HoL blocking) + flow control     │
│  • Pluggable congestion control (NewReno → CUBIC/BBR-lite)  │
│  • Tunable virtual network harness (loss, jitter, reorder)  │
├─────────────────────────────────────────────────────────────┤
│  Layer 2: Work-Stealing Async Runtime        │
│  • Multi-threaded executor (Chase-Lev work-stealing deques) │
│  • Cross-platform I/O reactor (polling: IOCP/epoll/kqueue)  │
│  • O(1) hierarchical hashed timing wheel for timers/PTO     │
├─────────────────────────────────────────────────────────────┤
│  Layer 1: Lock-Free Ring Buffers             │
│  • Cache-line-padded SPSC & MPMC bounded queues             │
│  • Acquire/Release atomics, batch push/pop, zero-alloc      │
│  • Formally verified with Miri (UB) + Loom (interleavings)  │
└─────────────────────────────────────────────────────────────┘
```

---

## Proposed Cargo Workspace Layout

```text
<project-name>/
├── Cargo.toml                 # Cargo workspace root
├── DESIGN.md                  # Architecture, memory layout, and tradeoff notes
├── crates/
│   ├── ringbuf/               # Companion #1: SPSC & MPMC lock-free queues
│   ├── runtime/               # Companion #2: Work-stealing executor + reactor + timer wheel
│   ├── transport/             # Flagship: QUIC-lite reliable UDP transport + virtual net sim
│   └── rpc/                   # Thin multiplexed RPC layer + TCP-vs-QUIC-lite benchmarks
└── benches/                   # End-to-end Criterion benchmarks & comparison scripts
```

---

## Phased Build Plan

### Phase 1 — Lock-Free Ring Buffers (`crates/ringbuf`)
**Goal:** Build a zero-allocation, cache-friendly concurrency primitive for passing packets and tasks between threads.

* **Core implementation:**
  * Bounded **SPSC** (Single-Producer, Single-Consumer) and **MPMC** (Multi-Producer, Multi-Consumer) ring buffers.
  * Raw storage via `UnsafeCell<MaybeUninit<T>>` with power-of-two capacity bitmasking.
  * `#[repr(align(64))]` cache-line padding on head/tail indices to prevent false sharing.
  * `Acquire`/`Release` atomic memory orderings and batch push/pop APIs.
* **Verification & benchmarks:**
  * Pass `cargo +nightly miri test` (zero undefined behavior / Stacked Borrows compliance).
  * Exhaustive thread-interleaving verification using `loom`.
  * `criterion` throughput and latency benchmarks vs. `crossbeam-channel` / `flume`.

---

### Phase 2 — Work-Stealing Async Runtime (`crates/runtime`)
**Goal:** Build a minimal multi-threaded async executor and I/O reactor that powers the transport layer instead of Tokio.

* **Core implementation:**
  * **Executor:** Per-worker Chase-Lev work-stealing deques, a global injection queue, thread parking, and custom `Task` headers (`Pin`, `Waker`, atomic task state machine).
  * **I/O Reactor:** Cross-platform OS readiness polling via the `polling` crate (`IOCP` on Windows, `epoll` on Linux, `kqueue` on macOS), exposing an async `UdpSocket`.
  * **Timer Wheel:** Hierarchical hashed timing wheel ($O(1)$ insert, cancel, and tick) to drive timeouts, packet pacing, and retransmission timers.
* **Verification & benchmarks:**
  * Task spawn/ping-pong latency and UDP echo throughput compared against `tokio`.

---

### Phase 3 — QUIC-lite Core & Fault-Injection Harness (`crates/transport`)
**Goal:** Build a reliable, multiplexed transport protocol over raw UDP sockets.

* **Core implementation:**
  * **Wire Protocol:** Zero-copy binary packet header and frame codec (`Stream`, `Ack`, `MaxData`, `MaxStreamData`, `Ping`, `Close`).
  * **Reliability & Loss Recovery:** Monotonically increasing packet numbers (eliminating TCP's retransmission ambiguity), SACK ranges, smoothed RTT / RTT variance estimation, and loss detection (packet-threshold + Probe Timeout).
  * **Stream Multiplexing:** Multiple independent bidirectional streams over a single UDP connection—a lost packet on Stream A never stalls delivery on Stream B (no Head-of-Line blocking).
  * **Virtual Network Simulator:** A `PacketIo` trait implemented by both real `UdpSocket` and a deterministic in-memory network simulator (configurable packet loss, reordering, duplication, latency, and bandwidth caps).
* **Verification:**
  * Property-based tests (`proptest`) and fuzzing (`cargo-fuzz`) on the binary frame parser.
  * Seeded fault-injection tests proving 100% reliable, in-order per-stream delivery under heavy loss and reordering.

---

### Phase 4 — Congestion Control, Flow Control & RPC (`crates/transport` + `crates/rpc`) *
**Goal:** Make the transport network-friendly under load and demonstrate it with a real multiplexed RPC workload.

* **Core implementation:**
  * **Flow Control:** Credit-based connection-level (`MaxData`) and per-stream (`MaxStreamData`) backpressure.
  * **Congestion Control:** Pluggable `CongestionController` trait—implement **NewReno** first, then **CUBIC** (or **BBR-lite**) plus token-bucket packet pacing.
  * **Multiplexed RPC Layer:** Request/response and streaming RPCs built on top of transport streams, using `crates/ringbuf` for backpressure between I/O and application handlers.
* **End-to-End Benchmarks:**
  * Compare concurrent multiplexed RPCs over **your QUIC-lite + runtime** vs. **Tokio + TCP** at 0%, 1%, and 5% packet loss.
  * Measure and chart p50/p99 tail latency and throughput to demonstrate Head-of-Line blocking elimination.

