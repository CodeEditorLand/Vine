//! # Security::Interceptor_New_Uses_Explicit_Token: an interceptor built with `New` accepts its explicit token and rejects the session token

#[tokio::test]
async fn Fn() {
	let (Addr, Shutdown, Task) =
		Serve(SessionInterceptor::New("explicit-test-token".to_string())).await;

	let mut Client = MountainServiceClient::connect(format!("http://{}", Addr))
		.await
		.expect("connect");

	let mut Explicit = Request::new(GenericRequest::default());

	Explicit.metadata_mut().insert(
		AuthTokenMetadataKey,
		"explicit-test-token".parse().expect("ascii token"),
	);

	Client
		.process_cocoon_request(Explicit)
		.await
		.expect("explicit token accepted");

	let mut Session = Request::new(GenericRequest::default());

	AttachToken(&mut Session).expect("attach session token");

	assert_eq!(
		Client
			.process_cocoon_request(Session)
			.await
			.expect_err("session token rejected by explicit interceptor")
			.code(),
		tonic::Code::Unauthenticated
	);

	assert!(!SessionToken().is_empty());

	let _ = Shutdown.send(());

	let _ = Task.await;
}

use tonic::Request;
use Vine::{
	Generated::{
		GenericRequest,
		mountain_service_client::MountainServiceClient,
	},
	Security::{
		Env::AuthTokenMetadataKey::Const as AuthTokenMetadataKey,
		Token::{
			AttachToken::Fn as AttachToken,
			SessionToken::Fn as SessionToken,
		},
	},
	Server::Security::SessionInterceptor::SecuritySessionInterceptor as SessionInterceptor,
};

use super::Serve::Fn as Serve;
