//! # Vine::Protocol::Test::Shape::ServicesAreTheThreeDeclared: the descriptor declares exactly the three services

#[test]
fn Fn() {

	let Files = Set();

	let Names:Vec<String> =
		Files[0].Services.iter().map(|S| S.Name.clone()).collect();

	assert_eq!(
		Names,

		vec!["MountainService", "CocoonService", "RendererService"]
	);
}

use super::super::Support::Set::Fn as Set;
