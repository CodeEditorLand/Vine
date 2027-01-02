//! # Vine::Server::Notification::Actions::Command::RegisterCommand::Channel: the batch queue handle
//!
//! ## Contract
//!
//! - `Item`: one queue entry - a `Registration { Emitter, Descriptor }` from
//!   one owner, or a `Barrier` marking a flush point.
//! - `RegisterCommandChannelRow`: holds the bounded sender into the
//!   registration coalescer.
//!
//! ## Limits
//!
//! - Does not emit directly: callers hand over a descriptor and return, so
//!   extension boot never awaits the renderer.

/// The queue handle.
pub struct RegisterCommandChannelRow {
	/// Bounded queue into the registration coalescer
	/// (`Support::Queue::Const`).
	pub(crate) Sender: Sender<Item::ChannelItemEnum>,
}

#[path = "Channel/Item.rs"]
pub mod Item;

use tokio::sync::mpsc::Sender;
