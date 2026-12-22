//! # Vine::Server::Notification::OutputChannelCoalesce::Channel: the queue
//! handle
//!
//! ## Contract
//!
//! - `Struct`: the sending half of the coalescing queue; each entry carries the
//!   emitter that will flush it. The queue is bounded at `Limit::Queue`, so a
//!   flood of appends cannot grow memory without limit: a full queue returns
//!   `Outcome::Full` and the caller emits inline.
//!
//! ## Limits
//!
//! - A spawn per call is not possible here: the flusher is started once by
//!   `Drain::Fn` through `State::Const`.

use std::sync::Arc;

use tokio::sync::mpsc::Sender;

use crate::Host::RendererEmitter;

use super::Item;

/// Sending half of the coalescing queue; each entry carries its emitter.
pub(crate) struct Struct {

	/// Bounded queue into the flusher task (`Limit::Queue` capacity).
	pub(crate) Sender:Sender<(Arc<dyn RendererEmitter>, Item::Struct)>,
}
