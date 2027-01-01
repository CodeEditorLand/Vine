//! # Client::State::Shared::Operations::NextGeneration: allocate a generation
//!
//! ## Contract
//!
//! - `Fn() -> u64`: allocates a new connection generation; generations are
//!   process-local and never reused.
//!
//! ## Limits
//!
//! - Resets when the process restarts.

/// Allocate a new connection generation. Generations are process-local and
/// never reused, so a stale task can be told apart from the live connection.
pub fn Fn() -> u64 {

	static Next:AtomicU64 = AtomicU64::new(1);

	Next.fetch_add(1, Ordering::AcqRel)
}

use std::sync::atomic::{AtomicU64, Ordering};
