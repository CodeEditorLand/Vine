//! # Vine::Server::Notification::OutputChannelCoalesce::Channel: the queue
//! handle
//!
//! ## Contract
//!
//! - `Struct`: the sending half of the coalescing queue; each entry carries the
//!   emitter that will flush it.
//!
//! ## Limits
//!
//! - A spawn per call is not possible here: the flusher is started once by
//!   `Drain::Fn` through `State::Const`.

use std::sync::Arc;

use tokio::sync::mpsc::UnboundedSender;

use crate::Host::RendererEmitter;
use super::Item;

/// Sending half of the coalescing queue; each entry carries its emitter.
pub(crate) struct Struct {
	/// Unbounded queue into the flusher task.
	pub(crate) Sender:UnboundedSender<(Arc<dyn RendererEmitter>, Item::Struct)>,
}
