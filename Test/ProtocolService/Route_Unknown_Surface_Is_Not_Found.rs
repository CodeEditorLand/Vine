//! # ProtocolService::Route_Unknown_Surface_Is_Not_Found: routing an unknown surface reports `NotFound` naming it

#[test]
fn Fn() {
	let Result = futures::executor::block_on(ProtocolService::Route(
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

use Vine::ProtocolService::{Generated, ProtocolService};
