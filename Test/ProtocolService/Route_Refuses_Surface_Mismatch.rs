//! # ProtocolService::Route_Refuses_Surface_Mismatch: routing refuses a surface mismatch with `InvalidArgument`

#[test]
fn Fn() {
	let Result = futures::executor::block_on(ProtocolService::Route(
		"ExtHostRPC/ExtHostAiEmbeddingVectorShape",
		tonic::Request::new(Generated::RpcRequest {
			surface: "ExtHostRPC/OtherShape".to_string(),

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

use Vine::ProtocolService::{Generated, ProtocolService};
