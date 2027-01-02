//! # Integration::Mountain_And_Cocoon_Services_Share_One_Authenticated_Server: mountain and cocoon services share one authenticated server

#[tokio::test]
async fn Fn() {
	let Server_ = Serve(None, SessionInterceptor::FromSession()).await;

	let mut Mountain =
		MountainServiceClient::connect(format!("http://{}", Server_.Addr))
			.await
			.expect("mountain connect");

	let mut Cocoon =
		CocoonServiceClient::connect(format!("http://{}", Server_.Addr))
			.await
			.expect("cocoon connect");

	let Parameter = b"{\"ok\":true}".to_vec();

	// MountainService: token-attached call echoes id and bytes.
	let Reply = Mountain
		.process_cocoon_request(With_Token(GenericRequest {
			request_identifier: 7,

			method: "ping".to_string(),

			parameter: Parameter.clone(),
		}))
		.await
		.expect("mountain authorized call")
		.into_inner();

	assert_eq!(Reply.request_identifier, 7);

	assert_eq!(Reply.result, Parameter);

	// MountainService: missing and wrong tokens are refused.
	assert_eq!(
		Mountain
			.process_cocoon_request(GenericRequest::default())
			.await
			.expect_err("missing token")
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
			.expect_err("wrong token")
			.code(),
		tonic::Code::Unauthenticated
	);

	// MountainService notification, cancel and bidi channel with the token.
	Mountain
		.send_cocoon_notification(With_Token(GenericNotification {
			method: "note".to_string(),

			parameter: b"[]".to_vec(),
		}))
		.await
		.expect("mountain notification");

	Mountain
		.cancel_operation(With_Token(CancelOperationRequest {
			request_identifier_to_cancel: 7,
		}))
		.await
		.expect("mountain cancel");

	Mountain
		.open_channel_from_cocoon(With_Token(tokio_stream::iter(
			Vec::<Envelope>::new(),
		)))
		.await
		.expect("mountain channel");

	assert_eq!(
		Mountain
			.send_cocoon_notification(GenericNotification::default())
			.await
			.expect_err("mountain notification missing token")
			.code(),
		tonic::Code::Unauthenticated
	);

	// CocoonService on the same router: unary, notification, cancel, stream.
	let Reply = Cocoon
		.process_mountain_request(With_Token(GenericRequest {
			request_identifier: 9,

			method: "echo".to_string(),

			parameter: Parameter.clone(),
		}))
		.await
		.expect("cocoon authorized call")
		.into_inner();

	assert_eq!(Reply.request_identifier, 9);

	assert_eq!(Reply.result, Parameter);

	Cocoon
		.send_mountain_notification(With_Token(GenericNotification {
			method: "note".to_string(),

			parameter: b"[]".to_vec(),
		}))
		.await
		.expect("cocoon notification");

	Cocoon
		.cancel_operation(With_Token(CancelOperationRequest {
			request_identifier_to_cancel: 9,
		}))
		.await
		.expect("cocoon cancel");

	Cocoon
		.open_channel_from_mountain(With_Token(tokio_stream::iter(Vec::<
			Envelope,
		>::new(
		))))
		.await
		.expect("cocoon channel");

	assert_eq!(Server_.Cocoon_Calls.load(Ordering::Relaxed), 2);

	assert_eq!(
		Cocoon
			.process_mountain_request(GenericRequest::default())
			.await
			.expect_err("cocoon missing token")
			.code(),
		tonic::Code::Unauthenticated
	);

	let _ = Server_.Shutdown.send(());

	let _ = Server_.Task.await;
}

use std::sync::atomic::Ordering;

use tonic::Request;
use Vine::{
	Generated::{
		CancelOperationRequest,
		Envelope,
		GenericNotification,
		GenericRequest,
		cocoon_service_client::CocoonServiceClient,
		mountain_service_client::MountainServiceClient,
	},
	Security::Env::AuthTokenMetadataKey::Const as AuthTokenMetadataKey,
	Server::Security::SessionInterceptor::SecuritySessionInterceptor as SessionInterceptor,
};

use super::{Serve::Fn as Serve, With_Token::Fn as With_Token};
