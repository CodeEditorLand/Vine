//! # Vine::Server::Notification::RegisterCommand::Channel: the batch queue handle
//!
//! ## Contract
//!
//! - `Item`: one queue entry - a `Registration { Emitter, Descriptor }` from
//!   one owner, or a `Barrier` marking a flush point.
//! - `Struct`: holds the bounded sender into the registration coalescer.
//!
//! ## Limits
//!
//! - Does not emit directly: callers hand over a descriptor and return, so
//!   extension boot never awaits the renderer.

use std::sync::Arc;

use serde_json::Value;

use tokio::sync::mpsc::Sender;

use crate::Host::RendererEmitter;

/// One queued item.
pub enum Item {

	/// A registration descriptor from one owner.
	Registration {
		/// The renderer emitter that receives this owner's batch.
		Emitter:Arc<dyn RendererEmitter>,

		/// The command descriptor (`commandId`, `id`, `kind`).
		Descriptor:Value,
	},

	/// Flush everything queued before this point, then continue.
	Barrier,
}

/// The queue handle.
pub struct Struct {

	/// Bounded queue into the registration coalescer
	/// (`Support::Queue::Capacity`).
	pub(crate) Sender:Sender<Item>,
}
