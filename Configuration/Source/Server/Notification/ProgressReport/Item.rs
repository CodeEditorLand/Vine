//! # ProgressReport::Item: one queued progress event
//!
//! ## What this is
//!
//! The emitter, the progress handle, the message and the increment for one
//! `progress.report` call.
//!
//! ## What it refuses
//!
//! - A host borrow: the emitter is captured as an `Arc` at enqueue time, so the
//!   flusher never holds the host across await points.

use std::sync::Arc;

use crate::Host::RendererEmitter;

pub struct Struct {

	pub(crate) Emitter:Arc<dyn RendererEmitter>,

	pub(crate) ProgressHandle:String,

	pub(crate) Message:String,

	pub(crate) Increment:f64,
}
