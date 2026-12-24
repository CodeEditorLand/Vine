//! # Vine::Protocol::Test::Methods::EveryMethodTypeResolvesToADeclaredMessage: every method input and output type resolves to a declared message

use super::super::super::Query::Messages::Fn as Messages;

use super::super::super::Query::Methods::Fn as Methods;

use super::super::Support::Set::Fn as Set;

#[test]
fn Fn() {
	let Files = Set();

	let Declared:std::collections::HashSet<String> =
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
