//! # Integration::SpawnBindTask_Serves_Through_ConnectionLimit_And_Preserves_Peer_Info: the spawned bind task serves through the connection limit and preserves peer info

#[tokio::test]
async fn Fn() {
	let (Shutdown, ShutdownRx) = tokio::sync::oneshot::channel::<()>();

	let Router = Server::builder().add_service(InterceptedService::new(
		MountainServiceServer::new(MountainStub),
		SessionInterceptor::FromSession(),
	));

	let Handle = Vine::Server::SpawnBindTaskWithShutdown::Fn(
		"Integration".to_string(),
		"127.0.0.1:0".parse().expect("loopback address"),
		Router,
		async move {
			let _ = ShutdownRx.await;
		},
	)
	.expect("bind loopback");

	let mut Mountain =
		MountainServiceClient::connect(format!("http://{}", Handle.Endpoint))
			.await
			.expect("connect");

	assert_eq!(
		Mountain
			.process_cocoon_request(With_Token(GenericRequest {
				request_identifier: 21,

				method: "ping".to_string(),

				parameter: b"{}".to_vec(),
			}))
			.await
			.expect("authorized call through the bounded listener")
			.into_inner()
			.request_identifier,
		21
	);

	assert_eq!(
		Mountain
			.process_cocoon_request(GenericRequest::default())
			.await
			.expect_err("missing token through the bounded listener")
			.code(),
		tonic::Code::Unauthenticated
	);

	drop(Mountain);

	let _ = Shutdown.send(());

	let Completion = Handle.Completion.await.expect("serve task joins");

	assert!(Completion.is_ok(), "server stops cleanly: {:?}", Completion);
}

use tonic::{service::interceptor::InterceptedService, transport::Server};
use Vine::{
	Generated::{
		GenericRequest,
		mountain_service_client::MountainServiceClient,
		mountain_service_server::MountainServiceServer,
	},
	Server::Security::SessionInterceptor::SecuritySessionInterceptor as SessionInterceptor,
};

use super::{MountainStub::MountainStub, With_Token::Fn as With_Token};
