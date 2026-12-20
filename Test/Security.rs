//! # Vine::Test::Security: end-to-end gRPC auth (interceptor + client token)
//!
//! ## Contract
//!
//! - `Interceptor_Accepts_Token_And_Rejects_Missing`: binds a real tonic
//!   `MountainService` server on loopback with
//!   `SessionInterceptor::FromSession` and calls it through
//!   `MountainServiceClient`: a request with `Security::AttachToken` succeeds,
//!   a request without metadata is rejected `Unauthenticated`, and a request
//!   with a wrong token is rejected `Unauthenticated`.
//! - `Interceptor_Rejects_NonLoopback` and `Interceptor_Rejects_Missing_Peer`
//!   prove the interceptor refuses requests without loopback peer information
//!   before checking the token.
//! - `Interceptor_New_Uses_Explicit_Token`: proves `SessionInterceptor::New`
//!   accepts the explicit token and rejects the process session token.
//!
//! ## Limits
//!
//! - Uses a stub `MountainService` implementation returning empty responses; it
//!   proves the transport authentication path, not service behaviour.
//! - TLS is covered by the `Security` unit tests (`ServerTLSFromEnv` /
//!   `ClientTLSFromEnv`); this file runs plaintext loopback.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

use std::pin::Pin;

use futures::Stream;
use tonic::{
	Request,
	Response,
	Status,
	Streaming,
	service::{Interceptor, interceptor::InterceptedService},
	transport::Server,
};
use Vine::{
	Generated::{
		CancelOperationRequest,
		Empty,
		Envelope,
		GenericNotification,
		GenericRequest,
		GenericResponse,
		mountain_service_client::MountainServiceClient,
		mountain_service_server::{MountainService, MountainServiceServer},
	},
	Security::{AttachToken, AuthTokenMetadataKey, SessionToken},
	Server::Security::SessionInterceptor,
};

/// Stub `MountainService` returning empty responses.
struct Stub;

type EnvelopeStream =
	Pin<Box<dyn Stream<Item = Result<Envelope, Status>> + Send + 'static>>;

#[tonic::async_trait]
impl MountainService for Stub {
	async fn process_cocoon_request(
		&self,
		_Request:Request<GenericRequest>,
	) -> Result<Response<GenericResponse>, Status> {
		Ok(Response::new(GenericResponse::default()))
	}

	async fn send_cocoon_notification(
		&self,
		_Request:Request<GenericNotification>,
	) -> Result<Response<Empty>, Status> {
		Ok(Response::new(Empty::default()))
	}

	async fn cancel_operation(
		&self,
		_Request:Request<CancelOperationRequest>,
	) -> Result<Response<Empty>, Status> {
		Ok(Response::new(Empty::default()))
	}

	type OpenChannelFromCocoonStream = EnvelopeStream;

	async fn open_channel_from_cocoon(
		&self,
		_Request:Request<Streaming<Envelope>>,
	) -> Result<Response<Self::OpenChannelFromCocoonStream>, Status> {
		Ok(Response::new(Box::pin(futures::stream::empty())))
	}
}

/// Spawns a loopback stub server with `Interceptor` and returns its address
/// plus the shutdown sender and join handle.
async fn Serve(
	Interceptor:SessionInterceptor,
) -> (
	std::net::SocketAddr,
	tokio::sync::oneshot::Sender<()>,
	tokio::task::JoinHandle<Result<(), tonic::transport::Error>>,
) {
	let Listener = tokio::net::TcpListener::bind("127.0.0.1:0")
		.await
		.expect("bind loopback");

	let Addr = Listener.local_addr().expect("local addr");

	let Incoming = tokio_stream::wrappers::TcpListenerStream::new(Listener);

	let (ShutdownTx, ShutdownRx) = tokio::sync::oneshot::channel::<()>();

	let Task = tokio::spawn(async move {
		Server::builder()
			.add_service(InterceptedService::new(
				MountainServiceServer::new(Stub),
				Interceptor,
			))
			.serve_with_incoming_shutdown(Incoming, async {
				let _ = ShutdownRx.await;
			})
			.await
	});

	(Addr, ShutdownTx, Task)
}

#[tokio::test]
async fn Interceptor_Accepts_Token_And_Rejects_Missing() {
	let (Addr, Shutdown, Task) = Serve(SessionInterceptor::FromSession()).await;

	let mut Client = MountainServiceClient::connect(format!("http://{}", Addr))
		.await
		.expect("connect");

	let mut Authorized = Request::new(GenericRequest::default());

	AttachToken(&mut Authorized).expect("attach token");

	let Reply = Client
		.process_cocoon_request(Authorized)
		.await
		.expect("authorized call");

	assert_eq!(Reply.into_inner(), GenericResponse::default());

	let Missing = Client
		.process_cocoon_request(GenericRequest::default())
		.await
		.expect_err("missing token rejected");

	assert_eq!(Missing.code(), tonic::Code::Unauthenticated);

	let mut Wrong = Request::new(GenericRequest::default());

	Wrong.metadata_mut().insert(
		AuthTokenMetadataKey,
		"wrong-token".parse().expect("ascii token"),
	);

	let Rejected = Client
		.process_cocoon_request(Wrong)
		.await
		.expect_err("wrong token rejected");

	assert_eq!(Rejected.code(), tonic::Code::Unauthenticated);

	let _ = Shutdown.send(());

	let _ = Task.await;
}

#[tokio::test]
async fn Interceptor_New_Uses_Explicit_Token() {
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

	let Rejected = Client
		.process_cocoon_request(Session)
		.await
		.expect_err("session token rejected by explicit interceptor");

	assert_eq!(Rejected.code(), tonic::Code::Unauthenticated);

	assert!(!SessionToken().is_empty());

	let _ = Shutdown.send(());

	let _ = Task.await;
}

#[test]
fn Interceptor_Rejects_NonLoopback_And_Missing_Peer() {
	let mut Interceptor = SessionInterceptor::New("token".to_string());

	let mut Request_ = Request::new(());

	Request_
		.metadata_mut()
		.insert(AuthTokenMetadataKey, "token".parse().expect("ascii"));

	let Error = Interceptor.call(Request_).expect_err("missing peer rejected");

	assert_eq!(Error.code(), tonic::Code::PermissionDenied);
}

/// One request with a `TcpConnectInfo` peer and an optional token.
fn Request_With_Peer(
	Peer:Option<std::net::SocketAddr>,

	Token:Option<&str>,
) -> Request<()> {
	let mut Request_ = Request::new(());

	Request_.extensions_mut().insert(
		tonic::transport::server::TcpConnectInfo {
			local_addr:Some("127.0.0.1:50051".parse().expect("local")),

			remote_addr:Peer,
		},
	);

	if let Some(Token) = Token {
		Request_.metadata_mut().insert(
			AuthTokenMetadataKey,
			Token.parse().expect("ascii token"),
		);
	}

	Request_
}

#[test]
fn Interceptor_Policy_Parity() {
	use Vine::Route::{Loopback_Policy, Remote_Policy};

	let Session = SessionToken();

	let Loopback_Peer:Option<std::net::SocketAddr> =
		Some("127.0.0.1:55000".parse().expect("loopback peer"));

	let Remote_Peer:Option<std::net::SocketAddr> =
		Some("10.0.0.5:55000".parse().expect("remote peer"));

	let mut Loopback = SessionInterceptor::FromPolicy(&Loopback_Policy);

	let mut Remote = SessionInterceptor::FromPolicy(&Remote_Policy);

	// Loopback peer with the session token passes both policies.
	assert!(
		Loopback
			.call(Request_With_Peer(Loopback_Peer, Some(Session)))
			.is_ok()
	);

	assert!(
		Remote
			.call(Request_With_Peer(Loopback_Peer, Some(Session)))
			.is_ok()
	);

	// Non-loopback peer with the token: loopback policy refuses, remote allows.
	let Error = Loopback
		.call(Request_With_Peer(Remote_Peer, Some(Session)))
		.expect_err("loopback policy refuses remote peer");

	assert_eq!(Error.code(), tonic::Code::PermissionDenied);

	assert!(
		Remote
			.call(Request_With_Peer(Remote_Peer, Some(Session)))
			.is_ok()
	);

	// Non-loopback peer without a token: remote policy still requires it.
	let Error = Remote
		.call(Request_With_Peer(Remote_Peer, None))
		.expect_err("remote policy requires token");

	assert_eq!(Error.code(), tonic::Code::Unauthenticated);

	let Error = Remote
		.call(Request_With_Peer(Remote_Peer, Some("wrong-token")))
		.expect_err("wrong token rejected");

	assert_eq!(Error.code(), tonic::Code::Unauthenticated);

	// Missing peer is refused fail-closed by both policies.
	assert_eq!(
		Loopback
			.call(Request_With_Peer(None, Some(Session)))
			.expect_err("loopback missing peer")
			.code(),
		tonic::Code::PermissionDenied
	);

	assert_eq!(
		Remote
			.call(Request_With_Peer(None, Some(Session)))
			.expect_err("remote missing peer")
			.code(),
		tonic::Code::PermissionDenied
	);
}
