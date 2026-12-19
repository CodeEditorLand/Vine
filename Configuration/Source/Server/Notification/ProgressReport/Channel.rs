//! # Vine::Server::Notification::ProgressReport::Channel: the queue handle
//!
//! ## Contract
//!
//! - `Struct`: holds the unbounded sender into the progress flusher task.
//!
//! ## Limits
//!
//! - Does not start a flusher: `State` owns the single initialisation, so a
//!   call only enqueues.

use tokio::sync::mpsc::UnboundedSender;

use super::Item;

/// Sending half of the progress queue.
pub struct Struct {
	/// Unbounded queue into the progress flusher task.
	pub(crate) Sender:UnboundedSender<Item::Struct>,
}
