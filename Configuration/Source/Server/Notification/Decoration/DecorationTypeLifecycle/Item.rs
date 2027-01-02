//! # Vine::Server::Notification::UI::Decoration::DecorationTypeLifecycle::Item: one queued decoration event
//!
//! ## Contract
//!
//! - `DecorationTypeLifecycleItemRow`: carries the renderer emitter, the
//!   `sky://decoration/<suffix>` channel and the payload of one create or
//!   dispose call.
//!
//! ## Limits
//!
//! - Holds an `Arc` emitter, not the host: the flusher never borrows the host
//!   across await points.

/// One queued decoration event.
pub struct DecorationTypeLifecycleItemRow {
	/// The renderer emitter that receives the batch for this owner.
	pub(crate) Emitter: Arc<dyn RendererEmitter>,

	/// The `sky://decoration/<suffix>` channel this payload belongs to.
	pub(crate) Channel: String,

	/// The notification payload to batch.
	pub(crate) Payload: Value,
}

use std::sync::Arc;

use serde_json::Value;

use crate::Host::RendererEmitter::HostRendererEmitter as RendererEmitter;
