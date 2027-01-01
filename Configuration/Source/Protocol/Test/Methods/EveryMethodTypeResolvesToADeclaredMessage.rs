//! # Vine::Protocol::Test::Methods::EveryMethodTypeResolvesToADeclaredMessage: every method input and output type resolves to a declared message

#[test]
fn Fn() {

	let Files = Set();

	let Declared:BBTreeSet<String> =
		Messages(&Files).into_iter().map(|M| M.Body.FullName).collect();

	for (Service, Method) in Methods(&Files) {
		assert!(
			Declared.contains(&Method.Body.InputType),

			"{}::{} input {} is not a declared message",

			Service,

			Method.Body.Name,

			Method.Body.InputType
		);

		assert!(
			Declared.contains(&Method.Body.OutputType),

			"{}::{} output {} is not a declared message",

			Service,

			Method.Body.Name,

			Method.Body.OutputType
		);
	}
}

use super::super::{
	super::Query::{Messages::Fn as Messages, Methods::Fn as Methods},
	Support::Set::Fn as Set,
};

use bbtree::unsync::BBTreeSet;
