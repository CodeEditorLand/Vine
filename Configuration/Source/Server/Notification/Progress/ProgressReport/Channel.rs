//! # Vine::Server::Notification::Progress::ProgressReport::Channel: the queue handle
//!
//! ## Contract
//!
//! - `Struct`: holds the bounded sender into the progress flusher task.
//!
//! ## Limits
//!
//! - Does not start a flusher: `State` owns the single initialisation, so a
//!   call only enqueues.

/// Sending half of the progress queue.
pub struct Struct {

	/// Bounded queue into the progress flusher task
	/// (`Support::Queue::Const`).
	pub(crate) Sender:Sender<Item::Struct>,
}

use tokio::sync::mpsc::Sender;

use super::Item;
