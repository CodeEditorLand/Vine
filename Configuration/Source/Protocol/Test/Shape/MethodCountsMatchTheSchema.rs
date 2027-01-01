//! # Vine::Protocol::Test::Shape::MethodCountsMatchTheSchema: each service declares its expected number of methods

#[test]
fn Fn() {
	let Files = Set();

	let Methods = Methods(&Files);

	let Mountain = Files[0]
		.Body
		.Services
		.iter()
		.find(|S| S.Body.Name == "MountainService")
		.map(|S| S.Body.Methods.len())
		.unwrap_or(0);

	let Cocoon = Files[0]
		.Body
		.Services
		.iter()
		.find(|S| S.Body.Name == "CocoonService")
		.map(|S| S.Body.Methods.len())
		.unwrap_or(0);

	let Renderer = Files[0]
		.Body
		.Services
		.iter()
		.find(|S| S.Body.Name == "RendererService")
		.map(|S| S.Body.Methods.len())
		.unwrap_or(0);

	println!(
		"descriptor: files={} methods={} mountain={} cocoon={} \
		 renderer={} messages={} enums={}",
		Files.len(),
		Methods.len(),
		Mountain,
		Cocoon,
		Renderer,
		Messages(&Files).len(),
		Files[0].Body.Enums.len()
	);

	assert_eq!(Mountain, 4);

	assert_eq!(Cocoon, 4);

	assert_eq!(Renderer, 5);

	assert_eq!(Methods.len(), 13);
}

use super::super::{
	super::Query::{Messages::Fn as Messages, Methods::Fn as Methods},
	Support::Set::Fn as Set,
};
