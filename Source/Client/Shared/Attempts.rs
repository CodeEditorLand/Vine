//! # Shared::Attempts: the retry budget
//!
//! ## What this is
//!
//! How many consecutive failures evict a pooled client and force a reconnect.
//!
//! ## Why it exists
//!
//! Air's gRPC server takes ~150-500 ms to bind after the process spawns, so ten
//! attempts at the base delay give a ~5 s window - enough for a cold start, short
//! enough that a dead sidecar does not hold boot.
//!
//! ## What it refuses
//!
//! - An infinite retry: passing this count evicts the client, so the next caller
//!   gets `ClientNotConnected` and triggers a fresh connect instead of hammering
//!   a dead channel.

pub const Const:usize = 10;
