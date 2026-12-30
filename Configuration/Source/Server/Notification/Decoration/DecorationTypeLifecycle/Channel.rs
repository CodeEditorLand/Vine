//! # Vine::Server::Notification::Decoration::DecorationTypeLifecycle::Channel: the queue handle
//!
//! ## Contract
//!
//! - `Struct`: holds the bounded sender into the decoration flusher task.
//!
//! ## Limits
//!
//! - Does not start a flusher: `State` owns the single initialisation, so a
//!   call only enqueues.

/// Sending half of the decoration queue.
pub struct Struct {

	/// Bounded queue into the decoration flusher task
	/// (`Support::Queue::Const`).
	pub(crate) Sender:Sender<Item::Struct>,
}

use tokio::sync::mpsc::Sender;

use super::Item;
