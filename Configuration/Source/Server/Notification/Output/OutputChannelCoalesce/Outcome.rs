//! # Vine::Server::Notification::UI::Output::OutputChannelCoalesce::Outcome: submit outcome
//!
//! ## Contract
//!
//! - `OutputChannelCoalesceOutcomeEnum`: `Queued`, `Disabled`, `Full` or
//!   `Closed`.
//!
//! ## Limits
//!
//! - A classification only.

/// What happened to a submitted append.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputChannelCoalesceOutcomeEnum {
	/// The coalescer owns the item and will flush it within `Window::Const`.
	Queued,

	/// Coalescing is disabled: the caller must flush inline.
	Disabled,

	/// The bounded queue is full: the caller must flush inline.
	Full,

	/// The flusher is gone: the caller must flush inline or drop explicitly.
	Closed,
}
