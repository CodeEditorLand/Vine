//! # WaterService::Route_Unknown_Surface_Is_Not_Found

#[test]
fn Fn() {

	let Result = futures::executor::block_on(WaterService::Route(
		"ExtHostRPC/UnknownShape",

		tonic::Request::new(Generated::RpcRequest::default()),
	));

	let Status = Result.expect_err("unknown surface");

	assert_eq!(Status.code(), tonic::Code::NotFound);

	assert!(
		Status.message().contains("Unknown_Surface:ExtHostRPC/UnknownShape"),

		"{}",

		Status.message()
	);
}

use Vine::WaterService::{Generated, WaterService};
