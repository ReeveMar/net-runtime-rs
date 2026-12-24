//! QUIC-lite reliable, multiplexed userspace transport over UDP.
//!
//! Components:
//! - Zero-copy binary packet and frame codec
//! - Monotonic packet numbers, SACK, RTT estimation, and loss detection
//! - Independent bidirectional streams and credit-based flow control
//! - Pluggable congestion control and virtual network simulator
