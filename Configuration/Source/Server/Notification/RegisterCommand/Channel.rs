//! # Notification::RegisterCommand::Channel: the batch queue handle
//!
//! ## What this is
//!
//! The sending half of the command-registration queue: one descriptor per call,
//! plus a barrier item an unregister call can enqueue so pending registrations
//! are emitted before its unregister event.
//!
//! ## What it refuses
//!
//! - A direct emit: callers hand over a descriptor and return, so extension
//!   boot never awaits the renderer.

use std::sync::Arc;

use serde_json::Value;

use tokio::sync::mpsc::UnboundedSender;

use crate::Host::RendererEmitter;

/// One queued item.
pub enum Item {

	/// A registration descriptor from one owner.
	Registration { Emitter:Arc<dyn RendererEmitter>, Descriptor:Value },

	/// Flush everything queued before this point, then continue.
	Barrier,
}

/// The queue handle.
pub struct Struct {

	pub(crate) Sender:UnboundedSender<Item>,
}
