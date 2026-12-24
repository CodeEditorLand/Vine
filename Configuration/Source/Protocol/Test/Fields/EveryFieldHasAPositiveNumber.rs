//! # Vine::Protocol::Test::Fields::EveryFieldHasAPositiveNumber: every field has a positive field number

use super::super::super::Query::Messages::Fn as Messages;

use super::super::Support::Set::Fn as Set;

#[test]
fn Fn() {
	for Message in Messages(&Set()) {
		for Field in &Message.Field {
			assert!(
				Field.Number > 0,
				"{}::{} has field number 0",
				Message.FullName,
				Field.Name
			);
		}
	}
}
