//! # Vine::Server::Notification::SetTextEditorDecorations::Channel: the queue handle
//!
//! ## Contract
//!
//! - `Struct`: holds `Sender: UnboundedSender<(Arc<dyn RendererEmitter>,
//!   Value)>`, the sending half of the decoration queue drained by the task
//!   `GetOrInitChannel` spawns.
//! - `MUST` tag each queued value with the emitter that produced it; the drain
//!   task consumes the pair.
//!
//! ## Limits
//!
//! - Does not await the renderer or confirm delivery; `Sender` only enqueues.
//! - Does not create the queue; `State::Const` owns the one process-wide
//!   handle.

use std::sync::Arc;

use serde_json::Value;
use tokio::sync::mpsc::UnboundedSender;

use crate::Host::RendererEmitter;

/// The sending half of the decoration queue: one emitter-tagged value per
/// extension call.
pub struct Struct {
	/// Queue sender paired with the emitter that produced each value.
	pub(crate) Sender:UnboundedSender<(Arc<dyn RendererEmitter>, Value)>,
}
