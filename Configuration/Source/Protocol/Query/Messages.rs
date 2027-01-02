//! # Vine::Protocol::Query::Messages: flatten every message
//!
//! ## Contract
//!
//! - `Fn(<Files>) -> Vec<Protocol::Contract::Message::MessageRow>`: every message in the set,
//!   including nested messages and map entries.
//!
//! ## Limits
//!
//! - Clones each message; order follows declaration order.

/// Every message in the set, including nested messages and map entries.
pub fn Fn(Files: &[File::FileRow]) -> Vec<Message::MessageRow> {
	fn Walk(Message: &Message::MessageRow, Out: &mut Vec<Message::MessageRow>) {
		Out.push(Message.clone());

		for Nested in &Message.Body.Nested {
			Walk(Nested, Out);
		}
	}

	let mut Out = Vec::new();

	for File in Files {
		for Message in &File.Body.Messages {
			Walk(Message, &mut Out);
		}
	}

	Out
}

use crate::Protocol::Contract::{File, Message};
