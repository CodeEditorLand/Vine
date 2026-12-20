//! # Vine::Server::Notification::OutputChannelCoalesce::Limit: the forced-flush ceiling
//!
//! ## Contract
//!
//! - `Const`: `64 * 1024` bytes; the buffered-byte ceiling per `(owner,
//!   channel)` before `Drain` flushes immediately.
//! - `Queue`: `1024` pending appends; the bounded capacity of the coalescing
//!   mpsc queue before `Submit` reports `Outcome::Full` and the caller emits
//!   inline.
//!
//! ## Limits
//!
//! - Measures UTF-8 bytes of the concatenated text only, not JSON framing or
//!   event overhead.
//!
//! Because: caps memory for any channel emitting unbounded text - a build
//! extension piping `cargo build` stdout - before the timer would fire.

/// Maximum buffered bytes per channel before a flush is forced.
pub(crate) const Const:usize = 64 * 1024;

/// Maximum pending appends in the bounded coalescing queue.
pub(crate) const Queue:usize =
	crate::Server::Notification::Support::Queue::Capacity;
