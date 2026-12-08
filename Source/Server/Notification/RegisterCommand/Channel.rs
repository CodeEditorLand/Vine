//! # Notification::RegisterCommand::Channel: the batch queue handle
//!
//! ## What this is
//!
//! The sending half of the command-registration queue: one descriptor per call,
//! drained by the task `GetOrInitChannel` spawns.
//!
//! ## What it refuses
//!
//! - A direct emit: callers hand over a descriptor and return, so extension boot
//!   never awaits the renderer.

use tokio::sync::mpsc::UnboundedSender;

use serde_json::Value;

pub struct Struct {
	pub(crate) Sender:UnboundedSender<Value>,
}
