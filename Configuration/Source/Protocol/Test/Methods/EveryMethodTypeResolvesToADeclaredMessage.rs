//! # Vine::Protocol::Test::Methods::EveryMethodTypeResolvesToADeclaredMessage: every method input and output type resolves to a declared message

#[test]
fn Fn() {
	let Files = Set();

	let Declared:BBTreeSet<String> =
		Messages(&Files).into_iter().map(|M| M.FullName).collect();

	for (Service, Method) in Methods(&Files) {
		assert!(
			Declared.contains(&Method.InputType),
			"{}::{} input {} is not a declared message",
			Service,
			Method.Name,
			Method.InputType
		);

		assert!(
			Declared.contains(&Method.OutputType),
			"{}::{} output {} is not a declared message",
			Service,
			Method.Name,
			Method.OutputType
		);
	}
}

use super::super::{
	super::Query::{Messages::Fn as Messages, Methods::Fn as Methods},
	Support::Set::Fn as Set,
};

use bbtree::unsync::BBTreeSet;
