//! # Vine::Server::Notification::UI::Output::OutputChannelCoalesce::Submit: submit an append
//!
//! ## Contract
//!
//! - `Fn(<Emitter>, <Channel>, <Value>) ->
//!   Outcome::OutputChannelCoalesceOutcomeEnum`: refuses when `Disabled::Fn()`
//!   is true (`Outcome::OutputChannelCoalesceOutcomeEnum::Disabled`), otherwise
//!   enqueues through `Drain::Fn()` and `Send_To::Fn`.
//!
//! ## Limits
//!
//! - Does not block on a full queue.

/// Submit a pending append for coalescing.
pub fn Fn(
	Emitter: Arc<dyn RendererEmitter>,

	Channel: String,

	Value: String,
) -> Outcome::OutputChannelCoalesceOutcomeEnum {
	if Disabled::Fn() {
		return Outcome::OutputChannelCoalesceOutcomeEnum::Disabled;
	}

	let Ch = Drain::Fn();

	Send_To::Fn(&Ch.Sender, Emitter, Channel, Value)
}

use std::sync::Arc;

use crate::Host::RendererEmitter::HostRendererEmitter as RendererEmitter;
use super::{Disabled, Drain, Outcome, Send_To};
