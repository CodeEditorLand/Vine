//! # Shared::Retry::Ceiling: the backoff ceiling
//!
//! ## What this is
//!
//! The cap on the exponential retry backoff.
//!
//! ## Why it exists
//!
//! Without this clamp the doubling series reaches ~102 s by attempt 9 and holds
//! boot for over three minutes on a dead sidecar.
//!
//! ## What it refuses
//!
//! - An unbounded backoff.

use std::time::Duration;

pub const Const:u64 = 5000;
