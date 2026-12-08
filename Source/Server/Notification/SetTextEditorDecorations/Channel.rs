//! # Notification::SetTextEditorDecorations::Channel: the queue handle
//!
//! ## What this is
//!
//! The sending half of the decoration queue: one value per extension call, drained
//! by the task `GetOrInitChannel` spawns.
//!
//! ## What it refuses
//!
//! - A direct emit: callers hand over a value and return, so a scroll burst never
//!   awaits the renderer.

use tokio::sync::mpsc::UnboundedSender;

use serde_json::Value;

pub struct Struct {
	pub(crate) Sender:UnboundedSender<Value>,
}
