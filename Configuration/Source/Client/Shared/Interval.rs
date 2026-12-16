//! # Shared::Interval: the health-check window
//!
//! ## What this is
//!
//! How long after its last successful activity a connection is still considered
//! fresh.
//!
//! ## What it refuses
//!
//! - A stale connection reported healthy: past this window
//!   `Client::CheckSideCarHealth::Fn` reports not-connected.

pub const Const:u64 = 30000;
