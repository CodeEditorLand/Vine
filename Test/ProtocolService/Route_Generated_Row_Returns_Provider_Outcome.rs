//! # ProtocolService::Route_Generated_Row_Returns_Provider_Outcome: routing a generated row returns the row's provider outcome with an empty payload

#[test]
fn Fn() {
	let Row =
		RPC::Find("ExtHostRPC/ExtHostAiEmbeddingVectorShape").expect("row");

	let Response = futures::executor::block_on(ProtocolService::Route(
		Row.Surface,
		tonic::Request::new(Generated::RpcRequest::default()),
	))
	.expect("route");

	assert_eq!(Response.get_ref().error, Outcome(Row.Provider, Row.Surface));

	assert!(Response.get_ref().payload.is_empty());
}

use Vine::{
	ProtocolGenerated::RPC,
	ProtocolService::{Generated, Outcome::Fn as Outcome, ProtocolService},
};
