//! # WaterService::Route_Refuses_Surface_Mismatch

use Vine::WaterService::{Generated, WaterService};

#[test]
fn Fn() {
	let Result = futures::executor::block_on(WaterService::Route(
		"ExtHostRPC/ExtHostAiEmbeddingVectorShape",
		tonic::Request::new(Generated::RpcRequest {
			surface:"ExtHostRPC/OtherShape".to_string(),

			..Default::default()
		}),
	));

	let Status = Result.expect_err("mismatch refused");

	assert_eq!(Status.code(), tonic::Code::InvalidArgument);

	assert!(
		Status.message().contains(
			"Surface_Mismatch:ExtHostRPC/ExtHostAiEmbeddingVectorShape:ExtHostRPC/OtherShape"
		),
		"{}",
		Status.message()
	);
}
