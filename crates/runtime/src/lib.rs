//! Minimal cross-platform work-stealing async runtime.
//!
//! Components:
//! - Multi-threaded work-stealing executor (Chase-Lev deques)
//! - Cross-platform I/O reactor (`IOCP` / `epoll` / `kqueue`)
//! - Hierarchical hashed timing wheel
