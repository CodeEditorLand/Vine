//! # WaterService::Generated_Trait_Method_Dispatches_MainThreadChatAgentsShape2

use Vine::WaterGenerated::RPC;
use Vine::WaterService::{Generated, Outcome::Fn as Outcome, WaterService};

#[test]
fn Fn() {
	let Response = futures::executor::block_on(
		<WaterService as Generated::ext_host_rpc_server::ExtHostRpc>::main_thread_chat_agents_shape2(
			&WaterService,
			tonic::Request::new(Generated::RpcRequest::default()),
		),
	)
	.expect("trait dispatch");

	let Row = RPC::Find("ExtHostRPC/MainThreadChatAgentsShape2").expect("row");

	assert_eq!(Response.get_ref().error, Outcome(Row.Provider, Row.Surface));
}
