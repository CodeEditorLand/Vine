//! # Vine::Server::Notification::Actions::Command::RegisterCommand::FlushBarrier: queue a barrier
//!
//! ## Contract
//!
//! - `Fn()`: enqueues a `Barrier` item so an unregister event cannot overtake a
//!   queued registration.
//!
//! ## Limits
//!
//! - Returns immediately; the barrier is asynchronous. A full or closed queue
//!   drops the barrier with a logged warning.

/// Flush everything queued before this point.
///
/// `UnregisterCommand` calls this so a queued registration cannot be emitted
/// after its unregister event.
pub(crate) fn Fn() {
	if GetOrInitChannel::Fn()
		.Sender
		.try_send(Channel::Item::ChannelItemEnum::Barrier)
		.is_err()
	{
		dev_log!(
			"commands",
			"warn: [RegisterCommand] barrier dropped: queue full or closed"
		);
	}
}

use crate::dev_log;
use super::{Channel, GetOrInitChannel};
