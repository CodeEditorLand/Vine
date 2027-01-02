//! # Vine::Multiplexer::State::Pending::FailAll: settle every waiter
//!
//! ## Contract
//!
//! - `Fn(&self, <Code>, <Message>)`: delivers one error response to every
//!   waiting caller and empties the map.
//!
//! ## Limits
//!
//! - The result is `Vec::new()` for every waiter.

impl MultiplexerPending {
	/// Deliver one error response to every waiting caller and empty the map.
	pub fn FailAll(&self, Code: i32, Message: &str) {
		let mut Identifiers: Vec<u64> = Vec::new();

		let _ = self.Map.scan::<u64, ()>(.., |Key, _| {
			Identifiers.push(*Key);

			std::ops::ControlFlow::Continue(())
		});

		for Identifier in Identifiers {
			match self.Remove(Identifier) {
				Some(Sender) => {
					let _ = Sender.send(crate::Generated::GenericResponse {
						error: Some(crate::Generated::RpcError {
							code: Code,

							data: Vec::new(),

							message: Message.to_string(),
						}),

						request_identifier: Identifier,

						result: Vec::new(),
					});
				},

				None => {},
			}
		}
	}
}

use super::MultiplexerPending;
