//! # DevLog::Now: the process-relative clock
//!
//! ## What this is
//!
//! A monotonic nanosecond timestamp relative to the first call.
//!
//! ## Why it exists
//!
//! Vine's notification fan-out stamps every frame; a `SystemTime::now()`
//! syscall per frame is the one cost this avoids.
//!
//! ## What it refuses
//!
//! - A wall-clock claim: the value is monotonic and process-relative, so it
//!   cannot be compared across processes or to a calendar time.

use std::time::Instant;

pub fn Fn() -> u64 {

	static START:once_cell::sync::Lazy<Instant> =
		once_cell::sync::Lazy::new(Instant::now);

	START.elapsed().as_nanos() as u64
}
