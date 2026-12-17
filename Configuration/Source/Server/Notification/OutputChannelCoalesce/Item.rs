//! # OutputChannelCoalesce::Item: one queued append
//!
//! ## What this is
//!
//! The channel name and the text one `output.append` carried.
//!
//! ## What it refuses
//!
//! - A host borrow: the emitter travels beside this item in the queue tuple, so
//!   the flusher never holds the host.

pub(crate) struct Struct {

	pub(crate) Channel:String,

	pub(crate) Value:String,
}
