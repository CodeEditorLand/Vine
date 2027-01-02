//! # Integration::Loopback_Policy_Interceptor_Accepts_Loopback_Peer: the loopback-policy interceptor accepts a loopback peer

#[tokio::test]
async fn Fn() {
	let Server_ =
		Serve(None, SessionInterceptor::FromPolicy(&Loopback_Policy)).await;

	let mut Mountain =
		MountainServiceClient::connect(format!("http://{}", Server_.Addr))
			.await
			.expect("mountain connect");

	assert_eq!(
		Mountain
			.process_cocoon_request(With_Token(GenericRequest {
				request_identifier: 13,

				method: "ping".to_string(),

				parameter: b"{}".to_vec(),
			}))
			.await
			.expect("loopback authorized call")
			.into_inner()
			.request_identifier,
		13
	);

	assert_eq!(
		Mountain
			.process_cocoon_request(GenericRequest::default())
			.await
			.expect_err("loopback missing token")
			.code(),
		tonic::Code::Unauthenticated
	);

	let mut Wrong = Request::new(GenericRequest::default());

	Wrong
		.metadata_mut()
		.insert(AuthTokenMetadataKey, "wrong-token".parse().expect("ascii"));

	assert_eq!(
		Mountain
			.process_cocoon_request(Wrong)
			.await
			.expect_err("loopback wrong token")
			.code(),
		tonic::Code::Unauthenticated
	);

	let _ = Server_.Shutdown.send(());

	let _ = Server_.Task.await;
}

use tonic::Request;
use Vine::{
	Generated::{
		GenericRequest,
		mountain_service_client::MountainServiceClient,
	},
	Route::Security::Policy::LoopbackPolicy::Const as Loopback_Policy,
	Security::Env::AuthTokenMetadataKey::Const as AuthTokenMetadataKey,
	Server::Security::SessionInterceptor::SecuritySessionInterceptor as SessionInterceptor,
};

use super::{Serve::Fn as Serve, With_Token::Fn as With_Token};
