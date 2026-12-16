//! # Shared::Legacy: the unwired connect timeout
//!
//! ## What this is
//!
//! A connection timeout kept for the streaming variant.
//!
//! ## What it refuses
//!
//! - A claim that it bounds the live path: `Client::TryConnectSingle::Fn` sets
//!   its own 30 s overall and 5 s connect timeouts, gated by
//!   `LAND_TONIC_TUNED`, so changing this constant does not change connect
//!   timing.

use std::time::Duration;

pub const Const:u64 = 10000;
