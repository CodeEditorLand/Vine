//! # Vine::Server::Notification::UI::Progress::ProgressReport::Item: one queued progress event
//!
//! ## Contract
//!
//! - `ProgressReportItemRow`: carries the renderer emitter, the progress
//!   handle, the message and the increment of one `progress.report` call.
//!
//! ## Limits
//!
//! - Holds an `Arc` emitter, not the host: the flusher never borrows the host
//!   across await points.

/// One queued progress event.
pub struct ProgressReportItemRow {
	/// The renderer emitter that receives the merged update.
	pub(crate) Emitter: Arc<dyn RendererEmitter>,

	/// The progress handle id the update belongs to.
	pub(crate) ProgressHandle: String,

	/// The latest message; empty means "keep the previous non-empty message".
	pub(crate) Message: String,

	/// The progress increment added to the group total.
	pub(crate) Increment: f64,
}

use std::sync::Arc;

use crate::Host::RendererEmitter::HostRendererEmitter as RendererEmitter;
