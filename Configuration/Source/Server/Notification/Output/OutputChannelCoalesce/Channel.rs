//! # Vine::Server::Notification::UI::Output::OutputChannelCoalesce::Channel: the queue
//! handle
//!
//! ## Contract
//!
//! - `OutputChannelCoalesceChannelRow`: the sending half of the coalescing
//!   queue; each entry carries the emitter that will flush it. The queue is
//!   bounded at `Limit::Queue::Const`, so a flood of appends cannot grow memory
//!   without limit: a full queue returns
//!   `Outcome::OutputChannelCoalesceOutcomeEnum::Full` and the caller emits
//!   inline.
//!
//! ## Limits
//!
//! - A spawn per call is not possible here: the flusher is started once by
//!   `Drain::Fn` through `State::Const`.

/// Sending half of the coalescing queue; each entry carries its emitter.
pub(crate) struct OutputChannelCoalesceChannelRow {
	/// Bounded queue into the flusher task (`Limit::Queue::Const` capacity).
	pub(crate) Sender:
		Sender<(Arc<dyn RendererEmitter>, Item::OutputChannelCoalesceItemRow)>,
}

use std::sync::Arc;

use tokio::sync::mpsc::Sender;

use crate::Host::RendererEmitter::HostRendererEmitter as RendererEmitter;
use super::Item;
