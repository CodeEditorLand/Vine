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
//! - `Cocoon_Security_Constants_Match_Vine`: reads Cocoon's
//!   `Source/Configuration/Route.ts` and `Source/Protocol/Relay.ts` and asserts
//!   the TS mirror uses Vine's exact env/header literals (`MOUNTAIN_ENABLE_TLS`,
//!   `x-vine-auth-token`, `VINE_AUTH_TOKEN`, `MOUNTAIN_TLS_CA`).
//! - `Consumers_Use_Vine_Security_Helpers`: reads Mountain's
//!   `Vine/Server/Initialize.rs` and Air's `Binary.rs` and asserts both servers
//!   use `Server::Security::SessionInterceptor::FromPolicy`,
//!   `Security::ServerTLSFromEnv` and a Vine interceptor wrapper
//!   (`InterceptedService::new` or tonic `with_interceptor`), and neither
//!   hand-rolls the `x-vine-auth-token` header.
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
		Request_
			.metadata_mut()
			.insert(AuthTokenMetadataKey, Token.parse().expect("ascii token"));
	}

	Request_
}

#[test]
fn Interceptor_Policy_Parity() {
	use Vine::Route::{
		Bridge_Policy, Disabled_Policy, Loopback_Policy, Remote_Policy,
	};

	let Session = SessionToken();

	let Loopback_Peer:Option<std::net::SocketAddr> =
		Some("127.0.0.1:55000".parse().expect("loopback peer"));

	let Remote_Peer:Option<std::net::SocketAddr> =
		Some("10.0.0.5:55000".parse().expect("remote peer"));

	// Every transport policy requires the token on loopback, refuses a
	// non-loopback peer unless it is Remote, and fails closed without a peer.
	for (Name, Policy) in [
		("Disabled", &Disabled_Policy),
		("Loopback", &Loopback_Policy),
		("Bridge", &Bridge_Policy),
		("Remote", &Remote_Policy),
	] {
		let Is_Remote = std::ptr::eq(Policy, &Remote_Policy);

		let mut Guard = SessionInterceptor::FromPolicy(Policy);

		assert!(
			Guard
				.call(Request_With_Peer(Loopback_Peer, Some(Session)))
				.is_ok(),

			"{Name}: loopback + token"
		);

		assert_eq!(
			Guard
				.call(Request_With_Peer(Loopback_Peer, None))
				.expect_err("missing token")
				.code(),

			tonic::Code::Unauthenticated,

			"{Name}: loopback missing token"
		);

		assert_eq!(
			Guard
				.call(Request_With_Peer(Loopback_Peer, Some("wrong-token")))
				.expect_err("wrong token")
				.code(),

			tonic::Code::Unauthenticated,

			"{Name}: loopback wrong token"
		);

		let Remote_Result =
			Guard.call(Request_With_Peer(Remote_Peer, Some(Session)));

		if Is_Remote {
			assert!(Remote_Result.is_ok(), "{Name}: remote peer + token");
		} else {
			assert_eq!(
				Remote_Result
					.expect_err("non-remote policy refuses remote peer")
					.code(),

				tonic::Code::PermissionDenied,

				"{Name}: remote peer + token"
			);
		}

		let No_Token_Result =
			Guard.call(Request_With_Peer(Remote_Peer, None));

		assert_eq!(
			No_Token_Result.expect_err("remote peer no token").code(),

			if Is_Remote {
				tonic::Code::Unauthenticated
			} else {
				tonic::Code::PermissionDenied
			},

			"{Name}: remote peer no token"
		);

		assert_eq!(
			Guard
				.call(Request_With_Peer(None, Some(Session)))
				.expect_err("missing peer")
				.code(),

			tonic::Code::PermissionDenied,

			"{Name}: missing peer"
		);
	}
}

#[test]
fn Cocoon_Security_Constants_Match_Vine() {

	assert_eq!(Vine::Security::AuthTokenEnv, "VINE_AUTH_TOKEN");

	assert_eq!(Vine::Security::AuthTokenMetadataKey, "x-vine-auth-token");

	assert_eq!(Vine::Security::EnableTLSEnv, "MOUNTAIN_ENABLE_TLS");

	assert_eq!(Vine::Security::TLSCaEnv, "MOUNTAIN_TLS_CA");

	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Cocoon = Root.join("..").join("Cocoon").join("Source");

	let Route_Text = std::fs::read_to_string(
		Cocoon.join("Configuration").join("Route.ts"),
	)
	.expect("read Cocoon Route.ts");

	let Relay_Text =
		std::fs::read_to_string(Cocoon.join("Protocol").join("Relay.ts"))
			.expect("read Cocoon Relay.ts");

	assert!(
		Route_Text.contains(&format!(
			"export const TlsEnv = \"{}\"",

			Vine::Security::EnableTLSEnv
		)),

		"Cocoon TlsEnv must equal Vine EnableTLSEnv"
	);

	assert!(
		Relay_Text.contains(&format!(
			"export const RelayTokenHeader = \"{}\"",

			Vine::Security::AuthTokenMetadataKey
		)),

		"Cocoon RelayTokenHeader must equal Vine AuthTokenMetadataKey"
	);

	assert!(
		Relay_Text.contains(&format!(
			"process.env[\"{}\"]",

			Vine::Security::AuthTokenEnv
		)),

		"Cocoon must read Vine AuthTokenEnv"
	);

	assert!(
		Relay_Text.contains(&format!(
			"process.env[\"{}\"]",

			Vine::Security::TLSCaEnv
		)),

		"Cocoon must read Vine TLSCaEnv"
	);
}

#[test]
fn Consumers_Use_Vine_Security_Helpers() {

	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Mountain = Root
		.join("..")
		.join("Mountain")
		.join("Configuration")
		.join("Source")
		.join("Vine")
		.join("Server")
		.join("Initialize.rs");

	let Air = Root
		.join("..")
		.join("Air")
		.join("Configuration")
		.join("Source")
		.join("Binary.rs");

	for (Name, Path) in [("Mountain", Mountain), ("Air", Air)] {
		let Text = std::fs::read_to_string(&Path)
			.unwrap_or_else(|Error| panic!("read {Name}: {Error}"));

		assert!(
			Text.contains("Server::Security::SessionInterceptor::FromPolicy"),

			"{Name} must use Vine SessionInterceptor::FromPolicy"
		);

		assert!(
			Text.contains("Security::ServerTLSFromEnv"),

			"{Name} must use Vine Security::ServerTLSFromEnv"
		);

		assert!(
			Text.contains("InterceptedService::new")
				|| Text.contains("with_interceptor"),

			"{Name} must wrap services with the Vine interceptor"
		);

		assert!(
			!Text.contains(&format!("\"{}\"", Vine::Security::AuthTokenMetadataKey)),

			"{Name} must not hand-roll the auth token header"
		);
	}
}
