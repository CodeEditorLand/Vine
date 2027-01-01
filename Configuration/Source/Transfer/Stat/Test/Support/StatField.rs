//! # Vine::Transfer::Stat::Test::Support::StatField: the `StatResponse` fields from the compiled descriptor

pub(crate) fn Fn() -> Vec<Field::ContractField> {

	Messages::Fn(&Files::Fn())
		.into_iter()
		.find(|Message| Message.Name == "StatResponse")
		.expect("StatResponse is declared")
		.Field
}

use crate::Protocol::{
	Contract::Field,
	Query::{Files, Messages},
};
