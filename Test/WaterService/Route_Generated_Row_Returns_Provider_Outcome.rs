//! # WaterService::Route_Generated_Row_Returns_Provider_Outcome

use Vine::WaterGenerated::RPC;
use Vine::WaterService::{Generated, Outcome::Fn as Outcome, WaterService};

#[test]
fn Fn() {
	let Row =
		RPC::Find("ExtHostRPC/ExtHostAiEmbeddingVectorShape").expect("row");

	let Response = futures::executor::block_on(WaterService::Route(
		Row.Surface,
		tonic::Request::new(Generated::RpcRequest::default()),
	))
	.expect("route");

	assert_eq!(Response.get_ref().error, Outcome(Row.Provider, Row.Surface));

	assert!(Response.get_ref().payload.is_empty());
}
