//! # Vine::Protocol::Query::Messages: flatten every message
//!
//! ## Contract
//!
//! - `Fn(<Files>) -> Vec<Message::Struct>`: every message in the set, including
//!   nested messages and map entries.
//!
//! ## Limits
//!
//! - Clones each message; order follows declaration order.

/// Every message in the set, including nested messages and map entries.
pub fn Fn(Files:&[File::Struct]) -> Vec<Message::Struct> {

	fn Walk(Message:&Message::Struct, Out:&mut Vec<Message::Struct>) {
		Out.push(Message.clone());

		for Nested in &Message.Nested {
			Walk(Nested, Out);
		}
	}

	let mut Out = Vec::new();

	for File in Files {
		for Message in &File.Messages {
			Walk(Message, &mut Out);
		}
	}

	Out
}

use crate::Protocol::Contract::{File, Message};
