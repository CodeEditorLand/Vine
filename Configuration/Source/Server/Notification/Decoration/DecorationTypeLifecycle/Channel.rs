//! # Vine::Server::Notification::UI::Decoration::DecorationTypeLifecycle::Channel: the queue handle
//!
//! ## Contract
//!
//! - `DecorationTypeLifecycleChannelRow`: holds the bounded sender into the
//!   decoration flusher task.
//!
//! ## Limits
//!
//! - Does not start a flusher: `State` owns the single initialisation, so a
//!   call only enqueues.

/// Sending half of the decoration queue.
pub struct DecorationTypeLifecycleChannelRow {
	/// Bounded queue into the decoration flusher task
	/// (`Server::Notification::Actions::Support::Queue::Const`).
	pub(crate) Sender: Sender<Item::DecorationTypeLifecycleItemRow>,
}

use tokio::sync::mpsc::Sender;

use super::Item;
