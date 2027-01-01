//! # Vine::Protocol::Test::Fields::EveryFieldHasAPositiveNumber: every field has a positive field number

#[test]
fn Fn() {

	for Message in Messages(&Set()) {
		for Field in &Message.Body.Field {
			assert!(
				Field.Body.Number > 0,

				"{}::{} has field number 0",

				Message.Body.FullName,

				Field.Body.Name
			);
		}
	}
}

use super::super::{
	super::Query::Messages::Fn as Messages,
	Support::Set::Fn as Set,
};
