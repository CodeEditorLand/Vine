//! # Vine::Server::Notification::UI::Decoration::SetTextEditorDecorations::Channel: the queue handle
//!
//! ## Contract
//!
//! - `SetTextEditorDecorationsChannelRow`: holds `Sender: Sender<(Arc<dyn
//!   RendererEmitter>, Value)>`, the bounded sending half of the decoration
//!   queue drained by the task `GetOrInitChannel::Fn` spawns.
//! - `MUST` tag each queued value with the emitter that produced it; the drain
//!   task consumes the pair.
//!
//! ## Limits
//!
//! - Does not await the renderer or confirm delivery; `Sender` only enqueues.
//! - Does not create the queue; `State::Const` owns the one process-wide
//!   handle.

/// The sending half of the decoration queue: one emitter-tagged value per
/// extension call.
pub struct SetTextEditorDecorationsChannelRow {
	/// Bounded queue sender paired with the emitter that produced each value.
	pub(crate) Sender: Sender<(Arc<dyn RendererEmitter>, Value)>,
}

use std::sync::Arc;

use serde_json::Value;
use tokio::sync::mpsc::Sender;

use crate::Host::RendererEmitter::HostRendererEmitter as RendererEmitter;
