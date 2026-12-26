//! # Vine::Server::Notification::Output::OutputChannelCoalesce::Send_To: non-blocking send
//!
//! ## Contract
//!
//! - `Fn(<Sender>, <Emitter>, <Channel>, <Value>) -> Outcome::Enum`: tries to
//!   enqueue one append on `Sender` without blocking and reports `Queued`,
//!   `Full` or `Closed`.
//!
//! ## Limits
//!
//! - Never waits for capacity; a full queue reports `Full`.

/// Try to enqueue one append on `Sender` without blocking.
pub(crate) fn Fn(
	Sender:&Sender<(Arc<dyn RendererEmitter>, Item::Struct)>,

	Emitter:Arc<dyn RendererEmitter>,

	Channel:String,

	Value:String,
) -> Outcome::Enum {

	match Sender.try_send((Emitter, Item::Struct { Channel, Value })) {
		Ok(()) => Outcome::Enum::Queued,

		Err(TrySendError::Full(_)) => Outcome::Enum::Full,

		Err(TrySendError::Closed(_)) => Outcome::Enum::Closed,
	}
}

use std::sync::Arc;

use tokio::sync::mpsc::{Sender, error::TrySendError};

use crate::Host::RendererEmitter::Trait as RendererEmitter;

use super::{Item, Outcome};
