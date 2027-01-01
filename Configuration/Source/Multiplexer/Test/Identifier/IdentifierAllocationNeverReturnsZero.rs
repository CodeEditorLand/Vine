//! # Vine::Multiplexer::Test::Identifier::IdentifierAllocationNeverReturnsZero: identifier allocation starts at one and never returns zero

#[test]
fn Fn() {

	let Instance = Fixture("ids");

	assert_eq!(Instance.AllocateIdentifier().expect("first"), 1);

	assert_eq!(Instance.AllocateIdentifier().expect("second"), 2);
}

use super::super::Support::Fixture::Fn as Fixture;
