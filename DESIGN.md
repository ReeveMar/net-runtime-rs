# Architecture & Design Notes

This document records the core architectural decisions, memory layouts, concurrency invariants, and performance tradeoffs across the three layers of the stack.

## 1. `ringbuf` — Lock-Free Ring Buffers
* **Goals:** Zero-allocation bounded SPSC and MPMC queues verified with `miri` and `loom`.
* **Memory Layout:**
  * Power-of-two capacity for bitmask indexing (`idx & (cap - 1)`).
  * `#[repr(align(64))]` cache-line padding on head/tail indices to prevent false sharing.
  * Raw slot storage via `UnsafeCell<MaybeUninit<T>>`.
* **Memory Ordering Invariants:** *(Document Acquire/Release/Relaxed choices and proofs here.)*

## 2. `runtime` — Work-Stealing Async Runtime
* **Executor:** Per-worker Chase-Lev work-stealing deques + global injection queue + thread parking.
* **I/O Reactor:** Cross-platform OS readiness polling (`IOCP` / `epoll` / `kqueue`) via `polling`.
* **Timer Wheel:** Hierarchical hashed timing wheel ($O(1)$ insert/cancel/tick) for timeouts and retransmission timers.

## 3. `transport` — QUIC-lite Reliable UDP Transport
* **Wire Format:** Zero-copy binary header and frame encoding (`Stream`, `Ack`, `MaxData`, `MaxStreamData`, `Ping`, `Close`).
* **Reliability & Loss Detection:** Monotonic packet numbers, SACK ranges, RTT estimation, packet-threshold + PTO loss recovery.
* **Multiplexing & Flow Control:** Independent bidirectional streams (no HoL blocking) with connection-level and per-stream flow control.
* **Congestion Control:** Pluggable `CongestionController` trait (`NewReno`, `CUBIC` / `BBR-lite`) + packet pacing.
* **Virtual Network Harness:** Deterministic `PacketIo` simulator for reproducible loss, reorder, jitter, and bandwidth tests.

## 4. `rpc` — Multiplexed RPC & Benchmarks
* **Framing & Backpressure:** Request/response and streaming RPCs over transport streams, bridged with `ringbuf`.
* **Benchmarks:** End-to-end latency (p50/p99) and throughput vs. `tokio` + TCP under 0%, 1%, and 5% packet loss.
