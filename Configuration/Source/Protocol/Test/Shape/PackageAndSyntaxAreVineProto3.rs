//! # Vine::Protocol::Test::Shape::PackageAndSyntaxAreVineProto3: the descriptor names the Vine package and proto3 syntax

#[test]
fn Fn() {

	let Files = Set();

	assert_eq!(Files.len(), 1);

	assert_eq!(Files[0].Package, "Vine");

	assert_eq!(Files[0].Syntax, "proto3");
}

use super::super::Support::Set::Fn as Set;
