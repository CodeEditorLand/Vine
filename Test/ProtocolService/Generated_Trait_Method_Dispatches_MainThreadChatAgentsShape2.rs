//! # ProtocolService::Generated_Trait_Method_Dispatches_MainThreadChatAgentsShape2: the generated trait method dispatches to the MainThreadChatAgentsShape2 row's provider outcome

#[test]
fn Fn() {
	let Response = futures::executor::block_on(
		<ProtocolService as Generated::ext_host_rpc_server::ExtHostRpc>::main_thread_chat_agents_shape2(
			&ProtocolService,

			tonic::Request::new(Generated::RpcRequest::default()),
		),
	)
	.expect("trait dispatch");

	let Row = RPC::Find("ExtHostRPC/MainThreadChatAgentsShape2").expect("row");

	assert_eq!(Response.get_ref().error, Outcome(Row.Provider, Row.Surface));
}

use Vine::{
	ProtocolGenerated::RPC,
	ProtocolService::{Generated, Outcome::Fn as Outcome, ProtocolService},
};
