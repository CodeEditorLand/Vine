//! # Vine::Server::Notification::UI::Progress::ProgressReport::Channel: the queue handle
//!
//! ## Contract
//!
//! - `ProgressReportChannelRow`: holds the bounded sender into the progress
//!   flusher task.
//! - Classification: operational channel handle (bounded sender), not a
//!   Container row; typed transport rows live in `Common::Notice::Channel`.
//!
//! ## Limits
//!
//! - Does not start a flusher: `State` owns the single initialisation, so a
//!   call only enqueues.

/// Sending half of the progress queue.
pub struct ProgressReportChannelRow {
	/// Bounded queue into the progress flusher task
	/// (`Server::Notification::Actions::Support::Queue::Const`).
	pub(crate) Sender: Sender<Item::ProgressReportItemRow>,
}

use tokio::sync::mpsc::Sender;

use super::Item;
