//! # Vine::Server::Notification::UI::Output::OutputChannelCoalesce::Send_To: non-blocking send
//!
//! ## Contract
//!
//! - `Fn(<Sender>, <Emitter>, <Channel>, <Value>) ->
//!   Outcome::OutputChannelCoalesceOutcomeEnum`: tries to enqueue one append on
//!   `Sender` without blocking and reports `Queued`, `Full` or `Closed`.
//!
//! ## Limits
//!
//! - Never waits for capacity; a full queue reports `Full`.

/// Try to enqueue one append on `Sender` without blocking.
pub(crate) fn Fn(
	Sender: &Sender<(
		Arc<dyn RendererEmitter>,
		Item::OutputChannelCoalesceItemRow,
	)>,

	Emitter: Arc<dyn RendererEmitter>,

	Channel: String,

	Value: String,
) -> Outcome::OutputChannelCoalesceOutcomeEnum {
	match Sender.try_send((
		Emitter,
		Item::OutputChannelCoalesceItemRow { Channel, Value },
	)) {
		Ok(()) => Outcome::OutputChannelCoalesceOutcomeEnum::Queued,

		Err(TrySendError::Full(_)) => {
			Outcome::OutputChannelCoalesceOutcomeEnum::Full
		},

		Err(TrySendError::Closed(_)) => {
			Outcome::OutputChannelCoalesceOutcomeEnum::Closed
		},
	}
}

use std::sync::Arc;

use tokio::sync::mpsc::{Sender, error::TrySendError};

use crate::Host::RendererEmitter::HostRendererEmitter as RendererEmitter;
use super::{Item, Outcome};
