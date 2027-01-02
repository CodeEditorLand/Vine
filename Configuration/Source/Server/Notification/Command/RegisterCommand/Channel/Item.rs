//! # Vine::Server::Notification::Actions::Command::RegisterCommand::Channel::Item: one queued item
//!
//! ## Contract
//!
//! - `ChannelItemEnum`: a `Registration { Emitter, Descriptor }` from one
//!   owner, or a `Barrier` marking a flush point.
//!
//! ## Limits
//!
//! - A queue entry only.

/// One queued item.
pub enum ChannelItemEnum {
	/// A registration descriptor from one owner.
	Registration {
		/// The renderer emitter that receives this owner's batch.
		Emitter: Arc<dyn RendererEmitter>,

		/// The command descriptor (`commandId`, `id`, `kind`).
		Descriptor: Value,
	},

	/// Flush everything queued before this point, then continue.
	Barrier,
}

use std::sync::Arc;

use serde_json::Value;

use crate::Host::RendererEmitter::HostRendererEmitter as RendererEmitter;
