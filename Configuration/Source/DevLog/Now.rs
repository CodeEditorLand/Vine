//! # DevLog::Now: the process-relative clock
//!
//! ## Contract
//!
//! - `Fn() -> u64`: monotonic nanoseconds elapsed since the first call, read
//!   from a `Lazy<Instant>` initialized once per process.
//!
//! ## Limits
//!
//! - Not a wall clock: the value cannot be compared across processes or to a
//!   calendar time, and the nanosecond count is truncated to `u64`.
//!
//! Because: Vine's notification fan-out stamps every frame, and a
//! `SystemTime::now()` syscall per frame is the one cost this avoids.

/// Nanoseconds since the first call in this process; monotonic and
/// process-relative.
pub fn Fn() -> u64 {

	static Start:once_cell::sync::Lazy<Instant> =
		once_cell::sync::Lazy::new(Instant::now);

	Start.elapsed().as_nanos() as u64
}

use std::time::Instant;
