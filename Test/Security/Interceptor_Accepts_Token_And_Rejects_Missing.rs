//! # Security::Interceptor_Accepts_Token_And_Rejects_Missing: the session interceptor accepts the attached token and rejects a wrong or missing one

#[tokio::test]
async fn Fn() {
	let (Addr, Shutdown, Task) = Serve(SessionInterceptor::FromSession()).await;

	let mut Client = MountainServiceClient::connect(format!("http://{}", Addr))
		.await
		.expect("connect");

	let mut Authorized = Request::new(GenericRequest::default());

	AttachToken(&mut Authorized).expect("attach token");

	assert_eq!(
		Client
			.process_cocoon_request(Authorized)
			.await
			.expect("authorized call")
			.into_inner(),
		GenericResponse::default()
	);

	assert_eq!(
		Client
			.process_cocoon_request(GenericRequest::default())
			.await
			.expect_err("missing token rejected")
			.code(),
		tonic::Code::Unauthenticated
	);

	let mut Wrong = Request::new(GenericRequest::default());

	Wrong.metadata_mut().insert(
		AuthTokenMetadataKey,
		"wrong-token".parse().expect("ascii token"),
	);

	assert_eq!(
		Client
			.process_cocoon_request(Wrong)
			.await
			.expect_err("wrong token rejected")
			.code(),
		tonic::Code::Unauthenticated
	);

	let _ = Shutdown.send(());

	let _ = Task.await;
}

use tonic::Request;
use Vine::{
	Generated::{
		GenericRequest,
		GenericResponse,
		mountain_service_client::MountainServiceClient,
	},
	Security::{
		Env::AuthTokenMetadataKey::Const as AuthTokenMetadataKey,
		Token::AttachToken::Fn as AttachToken,
	},
	Server::Security::SessionInterceptor::SecuritySessionInterceptor as SessionInterceptor,
};

use super::Serve::Fn as Serve;
