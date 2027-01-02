//! # Vine::Server::Notification::UI::Output::OutputChannelCoalesce::Item: one queued append
//!
//! ## Contract
//!
//! - `OutputChannelCoalesceItemRow`: carries the channel name and the text one
//!   `output.append` call delivered.
//!
//! ## Limits
//!
//! - Does not carry the emitter: it travels beside this item in the queue
//!   tuple, so the flusher never holds the host.

/// One queued output append.
pub(crate) struct OutputChannelCoalesceItemRow {
	/// The renderer channel name the text belongs to.
	pub(crate) Channel: String,

	/// The appended text.
	pub(crate) Value: String,
}
