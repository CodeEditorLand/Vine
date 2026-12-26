//! # Vine::Error::Delivery::ImplDisplay: `Display` for transport outcomes
//!
//! ## Contract
//!
//! - Each variant owns its message; `Timeout` names the elapsed milliseconds.
//!
//! ## Limits
//!
//! - The message is the flattened text used by
//!   `VineError::Enum::ToTonicStatus`.

impl std::fmt::Display for Enum {

	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Enum::NotAdmitted(Reason) => {
				write!(Formatter, "not admitted: {}", Reason)
			},

			Enum::NotSent(Reason) => {
				write!(Formatter, "not sent: {}", Reason)
			},

			Enum::RemoteRefused { Code, Message } => {
				write!(
					Formatter,

					"remote error: code={} message={}",

					Code, Message
				)
			},

			Enum::RemoteCancelled => write!(Formatter, "cancelled by peer"),

			Enum::Timeout { Milliseconds } => {
				write!(
					Formatter,

					"deadline of {}ms elapsed with the outcome unknown",

					Milliseconds
				)
			},

			Enum::CanceledBeforeSend => {
				write!(Formatter, "cancelled before send")
			},

			Enum::CanceledAfterSend => {
				write!(Formatter, "cancelled after send; outcome unknown")
			},

			Enum::ProtocolViolation(Detail) => {
				write!(Formatter, "protocol violation: {}", Detail)
			},

			Enum::StreamClosed(Detail) => {
				write!(Formatter, "stream closed: {}", Detail)
			},
		}
	}
}

use super::Enum;
