//! # Vine::Multiplexer::Test::Identifier::ExhaustedIdentifiersAreRefused: exhausted identifiers are refused

use std::sync::atomic::Ordering;

use super::super::Support::Fixture::Fn as Fixture;

#[test]
fn Fn() {
	let Instance = Fixture("ids");

	Instance.NextRequestIdentifier.store(u64::MAX, Ordering::Release);

	assert!(Instance.AllocateIdentifier().is_none());
}
