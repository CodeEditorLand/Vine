//! # Vine::Protocol::Test::Shape::PackageAndSyntaxAreVineProto3: the descriptor names the Vine package and proto3 syntax

#[test]
fn Fn() {

	let Files = Set();

	assert_eq!(Files.len(), 1);

	assert!(Files[0].Validate().is_ok());

	assert_eq!(Files[0].NoticeID, Files[0].Body.Name);

	assert_eq!(Files[0].Body.Package, "Vine");

	assert_eq!(Files[0].Body.Syntax, "proto3");
}

use super::super::Support::Set::Fn as Set;
