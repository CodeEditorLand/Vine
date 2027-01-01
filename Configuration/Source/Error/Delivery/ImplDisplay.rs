//! # Vine::Error::Delivery::ImplDisplay: `Display` for transport outcomes
//!
//! ## Contract
//!
//! - Each variant owns its message; `Timeout` names the elapsed milliseconds.
//!
//! ## Limits
//!
//! - The message is the flattened text used by
//!   `VineError::ErrorVineError::ToTonicStatus`.

impl std::fmt::Display for ErrorDelivery {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			ErrorDelivery::NotAdmitted(Reason) => {
				write!(Formatter, "not admitted: {}", Reason)
			},

			ErrorDelivery::NotSent(Reason) => {
				write!(Formatter, "not sent: {}", Reason)
			},

			ErrorDelivery::RemoteRefused { Code, Message } => {
				write!(
					Formatter,
					"remote error: code={} message={}",
					Code, Message
				)
			},

			ErrorDelivery::RemoteCancelled => {
				write!(Formatter, "cancelled by peer")
			},

			ErrorDelivery::Timeout { Milliseconds } => {
				write!(
					Formatter,
					"deadline of {}ms elapsed with the outcome unknown",
					Milliseconds
				)
			},

			ErrorDelivery::CanceledBeforeSend => {
				write!(Formatter, "cancelled before send")
			},

			ErrorDelivery::CanceledAfterSend => {
				write!(Formatter, "cancelled after send; outcome unknown")
			},

			ErrorDelivery::ProtocolViolation(Detail) => {
				write!(Formatter, "protocol violation: {}", Detail)
			},

			ErrorDelivery::StreamClosed(Detail) => {
				write!(Formatter, "stream closed: {}", Detail)
			},
		}
	}
}

use super::ErrorDelivery;
