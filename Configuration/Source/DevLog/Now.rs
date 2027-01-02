//! # DevLog::Now: the process-relative clock
//!
//! ## Contract
//!
//! - `Fn() -> u64`: monotonic nanoseconds elapsed since the first call, read
//!   from a `Lazy<Hosted::Time::System_Clock::System_Clock>` initialized once per process.
//!
//! ## Limits
//!
//! - Not a wall clock: the value cannot be compared across processes or to a
//!   calendar time, and the nanosecond count is truncated to `u64`.
//!
//! Because: Vine's notification fan-out stamps every frame, and an ambient
//! wall-clock read per frame is the one cost this avoids.

/// Nanoseconds since the first call in this process; monotonic and
/// process-relative.
pub fn Fn() -> u64 {
	static Start: once_cell::sync::Lazy<Hosted::Time::System_Clock::System_Clock> =
		once_cell::sync::Lazy::new(Hosted::Time::System_Clock::System_Clock::New);

	Start.Uptime().as_nanos() as u64
}
