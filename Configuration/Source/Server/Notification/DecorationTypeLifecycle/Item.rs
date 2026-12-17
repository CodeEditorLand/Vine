//! # DecorationTypeLifecycle::Item: one queued decoration event
//!
//! ## What this is
//!
//! The emitter, the `sky://decoration/<suffix>` channel and the payload for one
//! create or dispose call.
//!
//! ## What it refuses
//!
//! - A borrow of the host: the emitter is captured as an `Arc` at enqueue time,
//!   so the flusher never holds the host across await points.

use std::sync::Arc;

use serde_json::Value;

use crate::Host::RendererEmitter;

pub struct Struct {

	pub(crate) Emitter:Arc<dyn RendererEmitter>,

	pub(crate) Channel:String,

	pub(crate) Payload:Value,
}
