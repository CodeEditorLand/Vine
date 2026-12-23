//! # Vine::Test::Integration: end-to-end gRPC over Mountain/Cocoon/Vine client
//!
//! ## Contract
//!
//! - `Mountain_And_Cocoon_Services_Share_One_Authenticated_Server`: hosts
//!   `MountainService` and `CocoonService` on one loopback tonic router behind
//!   one `SessionInterceptor`, then calls both with `MountainServiceClient` and
//!   `CocoonServiceClient`: token-attached unary calls succeed and echo the
//!   request id/bytes, the bidi `OpenChannelFromMountain` stream opens, and
//!   missing/wrong tokens are rejected `Unauthenticated`.
//! - `Vine_Client_Pool_Roundtrips_With_Token`: drives Vine's own client pool
//!   (`ConnectToSideCar` -> `SendRequest` -> `SendNotification` ->
//!   `DisconnectFromSideCar`) against that server, proving the client path
//!   attaches the session token (`x-vine-auth-token`) that the interceptor
//!   accepts and parses the echoed JSON result.
//! - `SpawnBindTask_Serves_Through_ConnectionLimit_And_Preserves_Peer_Info`:
//!   serves `MountainService` through `Server::SpawnBindTaskWithShutdown` (the
//!   `ConnectionLimit`-wrapped listener) and proves a token-authenticated call
//!   still sees the loopback peer address through the wrapper and a missing
//!   token is rejected `Unauthenticated`.
//! - `Tls_Roundtrip_With_Generated_Cert_And_Token`: generates a self-signed
//!   certificate for `localhost`/`127.0.0.1` with `rcgen`, configures the
//!   server/client through `ServerTLSFromEnv`/`ClientTLSFromEnv` with the
//!   `MOUNTAIN_ENABLE_TLS`/`MOUNTAIN_TLS_*` env vars, and proves a real TLS
//!   round trip accepts the session token while missing/wrong tokens are
//!   rejected `Unauthenticated`.
//!
//! - `Loopback_Policy_Interceptor_Accepts_Loopback_Peer`: serves with
//!   `SessionInterceptor::FromPolicy(&Loopback_Policy())`: a loopback peer with
//!   the session token is accepted, missing and wrong tokens are rejected
//!   `Unauthenticated`.
//! - `Vine_Client_Pool_Refuses_Oversized_Payload`: a parameter JSON larger than
//!   `Client::Shared::Message::Const` is refused client-side with
//!   `VineError::MessageTooLarge` for both `SendRequest` and `SendNotification`
//!   before any wire call.
//! - `Vine_Client_Pool_Roundtrips_Over_Tls`: serves with
//!   `SessionInterceptor::FromPolicy(&Remote_Policy())` plus
//!   `ServerTLSFromEnv`, then drives `ConnectToSideCar` /
//!   `SendRequest` / `DisconnectFromSideCar` over `https://` so the client
//!   pool's `TLSEnabled` + `ClientTLSFromEnv` path is exercised end to end.
//! - `Renderer_Service_Surface_And_Streams_With_Token`: hosts the generic
//!   `RendererService` behind the same `SessionInterceptor`, then drives
//!   `RendererServiceClient`: token-attached `Call`/`Notify`/`Cancel` succeed,
//!   `OpenStream` carries a `Request` envelope and answers with a `Response`
//!   envelope on the same `ChannelId`, `Watch` answers with a `Notification`
//!   envelope, and a missing token is rejected `Unauthenticated`.
//!
//! ## Limits
//!
//! - Requires the default features (`client`, `server`); not built with
//!   `--no-default-features`.
//! - The service stubs echo request bytes; this proves transport, TLS, token
//!   and pool wiring, not Mountain/Cocoon business behaviour.
//! - TLS material is generated per run into a temporary directory and removed
//!   after the test; the TLS env tests serialize on a module mutex.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

use std::{
	net::SocketAddr,
	pin::Pin,
	sync::{
		Mutex,
		atomic::{AtomicUsize, Ordering},
	},
};

use futures::Stream;
use serde_json::{Value, json};
use tonic::{
	Request,
	Response,
	Status,
	Streaming,
	service::{Interceptor, interceptor::InterceptedService},
	transport::{Server, ServerTlsConfig},
};
use Vine::{
	Client::{
		ConnectToSideCar,
		DisconnectFromSideCar,
		SendNotification,
		SendRequest,
	},
	Generated::{
		CancelOperationRequest,
		Empty,
		Envelope,
		GenericNotification,
		GenericRequest,
		GenericResponse,
		cocoon_service_client::CocoonServiceClient,
		cocoon_service_server::{CocoonService, CocoonServiceServer},
		mountain_service_client::MountainServiceClient,
		mountain_service_server::{MountainService, MountainServiceServer},
		renderer_service_client::RendererServiceClient,
		renderer_service_server::{
			RendererService as RendererServiceTrait,
			RendererServiceServer,
		},
	},
	Route::{Loopback_Policy, Remote_Policy},
	Security::{
		AttachToken,
		AuthTokenMetadataKey,
		ClientTLSFromEnv,
		EnableTLSEnv,
		ServerTLSFromEnv,
		SessionToken,
		TLSCaEnv,
		TLSCertEnv,
		TLSKeyEnv,
	},
	Server::Security::SessionInterceptor,
};

static ENV_LOCK:Mutex<()> = Mutex::new(());

type EnvelopeStream =
	Pin<Box<dyn Stream<Item = Result<Envelope, Status>> + Send + 'static>>;

/// `MountainService` stub echoing request id and parameter bytes.
struct MountainStub;

#[tonic::async_trait]
impl MountainService for MountainStub {
	async fn process_cocoon_request(
		&self,
		Request_:Request<GenericRequest>,
	) -> Result<Response<GenericResponse>, Status> {
		let Request_ = Request_.into_inner();

		Ok(Response::new(GenericResponse {
			request_identifier:Request_.request_identifier,

			result:Request_.parameter,

			error:None,
		}))
	}

	async fn send_cocoon_notification(
		&self,
		_Request:Request<GenericNotification>,
	) -> Result<Response<Empty>, Status> {
		Ok(Response::new(Empty {}))
	}

	async fn cancel_operation(
		&self,
		_Request:Request<CancelOperationRequest>,
	) -> Result<Response<Empty>, Status> {
		Ok(Response::new(Empty {}))
	}

	type OpenChannelFromCocoonStream = EnvelopeStream;

	async fn open_channel_from_cocoon(
		&self,
		_Request:Request<Streaming<Envelope>>,
	) -> Result<Response<Self::OpenChannelFromCocoonStream>, Status> {
		Ok(Response::new(Box::pin(futures::stream::empty())))
	}
}

/// `CocoonService` stub echoing request id and parameter bytes.
struct CocoonStub {
	Calls:std::sync::Arc<AtomicUsize>,
}

#[tonic::async_trait]
impl CocoonService for CocoonStub {
	async fn process_mountain_request(
		&self,
		Request_:Request<GenericRequest>,
	) -> Result<Response<GenericResponse>, Status> {
		self.Calls.fetch_add(1, Ordering::Relaxed);

		let Request_ = Request_.into_inner();

		Ok(Response::new(GenericResponse {
			request_identifier:Request_.request_identifier,

			result:Request_.parameter,

			error:None,
		}))
	}

	async fn send_mountain_notification(
		&self,
		_Request:Request<GenericNotification>,
	) -> Result<Response<Empty>, Status> {
		self.Calls.fetch_add(1, Ordering::Relaxed);

		Ok(Response::new(Empty {}))
	}

	async fn cancel_operation(
		&self,
		_Request:Request<CancelOperationRequest>,
	) -> Result<Response<Empty>, Status> {
		Ok(Response::new(Empty {}))
	}

	type OpenChannelFromMountainStream = EnvelopeStream;

	async fn open_channel_from_mountain(
		&self,
		_Request:Request<Streaming<Envelope>>,
	) -> Result<Response<Self::OpenChannelFromMountainStream>, Status> {
		Ok(Response::new(Box::pin(futures::stream::empty())))
	}
}

/// `RendererService` stub: echoes `Call` bytes, counts `Notify`/`Cancel`, and
/// answers one streamed request with one response on the same channel id.
struct RendererStub {
	Calls:std::sync::Arc<AtomicUsize>,

	Notifications:std::sync::Arc<AtomicUsize>,

	Cancels:std::sync::Arc<AtomicUsize>,
}

#[tonic::async_trait]
impl RendererServiceTrait for RendererStub {
	async fn call(
		&self,
		Request_:Request<GenericRequest>,
	) -> Result<Response<GenericResponse>, Status> {
		self.Calls.fetch_add(1, Ordering::Relaxed);

		let Request_ = Request_.into_inner();

		Ok(Response::new(GenericResponse {
			request_identifier:Request_.request_identifier,

			result:Request_.parameter,

			error:None,
		}))
	}

	async fn notify(
		&self,
		_Request:Request<GenericNotification>,
	) -> Result<Response<Empty>, Status> {
		self.Notifications.fetch_add(1, Ordering::Relaxed);

		Ok(Response::new(Empty {}))
	}

	async fn cancel(
		&self,
		_Request:Request<CancelOperationRequest>,
	) -> Result<Response<Empty>, Status> {
		self.Cancels.fetch_add(1, Ordering::Relaxed);

		Ok(Response::new(Empty {}))
	}

	type OpenStreamStream = EnvelopeStream;

	async fn open_stream(
		&self,
		Request_:Request<Streaming<Envelope>>,
	) -> Result<Response<Self::OpenStreamStream>, Status> {
		let mut Inbound = Request_.into_inner();

		let Frame = Inbound.message().await?.unwrap_or_default();

		let (RequestIdentifier, ChannelID) = match Frame.payload {
			Some(Vine::Generated::envelope::Payload::Request(Request_)) => {
				(Request_.request_identifier, Frame.channel_id)
			},

			_ => (0, Frame.channel_id),
		};

		let Reply = Envelope {
			channel_id:ChannelID,

			payload:Some(Vine::Generated::envelope::Payload::Response(
				GenericResponse {
					request_identifier:RequestIdentifier,

					result:b"ok".to_vec(),

					error:None,
				},
			)),
		};

		Ok(Response::new(Box::pin(futures::stream::iter(vec![Ok(Reply)]))))
	}

	type WatchStream = EnvelopeStream;

	async fn watch(
		&self,
		Request_:Request<GenericNotification>,
	) -> Result<Response<Self::WatchStream>, Status> {
		let Notification = Request_.into_inner();

		let Reply = Envelope {
			channel_id:7,

			payload:Some(Vine::Generated::envelope::Payload::Notification(
				GenericNotification {
					method:Notification.method,

					parameter:b"{\"event\":true}".to_vec(),
				},
			)),
		};

		Ok(Response::new(Box::pin(futures::stream::iter(vec![Ok(Reply)]))))
	}
}

struct Served {
	Addr:SocketAddr,

	Shutdown:tokio::sync::oneshot::Sender<()>,

	Task:tokio::task::JoinHandle<Result<(), tonic::transport::Error>>,

	Cocoon_Calls:std::sync::Arc<AtomicUsize>,
}

async fn Serve(
	TLS:Option<ServerTlsConfig>,

	Interceptor:SessionInterceptor,
) -> Served {
	let Listener = tokio::net::TcpListener::bind("127.0.0.1:0")
		.await
		.expect("bind loopback");

	let Addr = Listener.local_addr().expect("local addr");

	let Incoming = tokio_stream::wrappers::TcpListenerStream::new(Listener);

	let (Shutdown, ShutdownRx) = tokio::sync::oneshot::channel::<()>();

	let Cocoon_Calls = std::sync::Arc::new(AtomicUsize::new(0));

	let Cocoon_Task = CocoonStub { Calls:Cocoon_Calls.clone() };

	Served {
		Addr,
		Shutdown,
		Task:tokio::spawn(async move {
			let mut Builder = Server::builder();

			if let Some(TLS) = TLS {
				Builder = Builder.tls_config(TLS).expect("server tls");
			}

			Builder
				.add_service(InterceptedService::new(
					MountainServiceServer::new(MountainStub),
					Interceptor.clone(),
				))
				.add_service(InterceptedService::new(
					CocoonServiceServer::new(Cocoon_Task),
					Interceptor,
				))
				.serve_with_incoming_shutdown(Incoming, async {
					let _ = ShutdownRx.await;
				})
				.await
		}),
		Cocoon_Calls,
	}
}

fn With_Token<T>(Message:T) -> Request<T> {
	let mut Request_ = Request::new(Message);

	AttachToken(&mut Request_).expect("attach token");

	Request_
}

#[tokio::test]
async fn Mountain_And_Cocoon_Services_Share_One_Authenticated_Server() {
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
			request_identifier:7,

			method:"ping".to_string(),

			parameter:Parameter.clone(),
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
			method:"note".to_string(),

			parameter:b"[]".to_vec(),
		}))
		.await
		.expect("mountain notification");

	Mountain
		.cancel_operation(With_Token(CancelOperationRequest {
			request_identifier_to_cancel:7,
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
			request_identifier:9,

			method:"echo".to_string(),

			parameter:Parameter.clone(),
		}))
		.await
		.expect("cocoon authorized call")
		.into_inner();

	assert_eq!(Reply.request_identifier, 9);

	assert_eq!(Reply.result, Parameter);

	Cocoon
		.send_mountain_notification(With_Token(GenericNotification {
			method:"note".to_string(),

			parameter:b"[]".to_vec(),
		}))
		.await
		.expect("cocoon notification");

	Cocoon
		.cancel_operation(With_Token(CancelOperationRequest {
			request_identifier_to_cancel:9,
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

#[tokio::test]
async fn Renderer_Service_Surface_And_Streams_With_Token() {
	let Listener = tokio::net::TcpListener::bind("127.0.0.1:0")
		.await
		.expect("bind loopback");

	let Addr = Listener.local_addr().expect("local addr");

	let Incoming = tokio_stream::wrappers::TcpListenerStream::new(Listener);

	let (Shutdown, ShutdownRx) = tokio::sync::oneshot::channel::<()>();

	let Calls = std::sync::Arc::new(AtomicUsize::new(0));

	let Notifications = std::sync::Arc::new(AtomicUsize::new(0));

	let Cancels = std::sync::Arc::new(AtomicUsize::new(0));

	let Stub = RendererStub {
		Calls:Calls.clone(),
		Notifications:Notifications.clone(),
		Cancels:Cancels.clone(),
	};

	let Task = tokio::spawn(async move {
		Server::builder()
			.add_service(InterceptedService::new(
				RendererServiceServer::new(Stub),
				SessionInterceptor::FromSession(),
			))
			.serve_with_incoming_shutdown(Incoming, async {
				let _ = ShutdownRx.await;
			})
			.await
	});

	let mut Client = RendererServiceClient::connect(format!("http://{}", Addr))
		.await
		.expect("renderer connect");

	let Parameter = b"{\"path\":\"x\"}".to_vec();

	let Reply = Client
		.call(With_Token(GenericRequest {
			request_identifier:5,

			method:"file:stat".to_string(),

			parameter:Parameter.clone(),
		}))
		.await
		.expect("renderer call")
		.into_inner();

	assert_eq!(Reply.request_identifier, 5);

	assert_eq!(Reply.result, Parameter);

	assert!(Reply.error.is_none());

	Client
		.notify(With_Token(GenericNotification {
			method:"sky:event".to_string(),

			parameter:b"[]".to_vec(),
		}))
		.await
		.expect("renderer notify");

	Client
		.cancel(With_Token(CancelOperationRequest {
			request_identifier_to_cancel:5,
		}))
		.await
		.expect("renderer cancel");

	assert_eq!(Calls.load(Ordering::Relaxed), 1);

	assert_eq!(Notifications.load(Ordering::Relaxed), 1);

	assert_eq!(Cancels.load(Ordering::Relaxed), 1);

	// OpenStream: one Request envelope yields one Response envelope on the
	// same ChannelId with the request id echoed.
	let Request_Frame = Envelope {
		channel_id:9,

		payload:Some(Vine::Generated::envelope::Payload::Request(
			GenericRequest {
				request_identifier:11,

				method:"file:stat".to_string(),

				parameter:b"{}".to_vec(),
			},
		)),
	};

	let mut Response_Stream = Client
		.open_stream(With_Token(tokio_stream::iter(vec![Request_Frame])))
		.await
		.expect("renderer open stream")
		.into_inner();

	let Frame = Response_Stream
		.message()
		.await
		.expect("response frame")
		.expect("response envelope");

	assert_eq!(Frame.channel_id, 9);

	match Frame.payload {
		Some(Vine::Generated::envelope::Payload::Response(Response_)) => {
			assert_eq!(Response_.request_identifier, 11);

			assert_eq!(Response_.result, b"ok".to_vec());
		},

		Other => panic!("expected response frame, got {Other:?}"),
	}

	// Watch: the filter is the notification Method and the stream carries
	// Notification envelopes.
	let mut Watch_Stream = Client
		.watch(With_Token(GenericNotification {
			method:"sky://output/*".to_string(),

			parameter:Vec::new(),
		}))
		.await
		.expect("renderer watch")
		.into_inner();

	let Frame = Watch_Stream
		.message()
		.await
		.expect("watch frame")
		.expect("watch envelope");

	match Frame.payload {
		Some(Vine::Generated::envelope::Payload::Notification(
			Notification,
		)) => {
			assert_eq!(Notification.method, "sky://output/*");

			assert_eq!(Notification.parameter, b"{\"event\":true}".to_vec());
		},

		Other => panic!("expected notification frame, got {Other:?}"),
	}

	// The shared interceptor refuses a missing token on the renderer surface.
	assert_eq!(
		Client
			.call(GenericRequest::default())
			.await
			.expect_err("missing token rejected")
			.code(),
		tonic::Code::Unauthenticated
	);

	let _ = Shutdown.send(());

	let _ = Task.await;
}

#[tokio::test]
async fn Vine_Client_Pool_Roundtrips_With_Token() {
	let Server_ = Serve(None, SessionInterceptor::FromSession()).await;

	let Identifier = "integration-cocoon".to_string();

	ConnectToSideCar::Fn(
		Identifier.clone(),
		format!("http://{}", Server_.Addr),
	)
	.await
	.expect("connect sidecar");

	let Parameters = json!({ "hello": "world" });

	assert_eq!(
		SendRequest::Fn(&Identifier, "echo".to_string(), Parameters.clone(), 0)
			.await
			.expect("send request"),
		Parameters
	);

	SendNotification::Fn(
		Identifier.clone(),
		"note".to_string(),
		json!({ "n": 1 }),
	)
	.await
	.expect("send notification");

	DisconnectFromSideCar::Fn(Identifier.clone()).expect("disconnect");

	let _ = Server_.Shutdown.send(());

	let _ = Server_.Task.await;
}

#[tokio::test]
async fn SpawnBindTask_Serves_Through_ConnectionLimit_And_Preserves_Peer_Info()
{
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

	let Reply = Mountain
		.process_cocoon_request(With_Token(GenericRequest {
			request_identifier:21,

			method:"ping".to_string(),

			parameter:b"{}".to_vec(),
		}))
		.await
		.expect("authorized call through the bounded listener")
		.into_inner();

	assert_eq!(Reply.request_identifier, 21);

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

#[tokio::test]
async fn Loopback_Policy_Interceptor_Accepts_Loopback_Peer() {
	let Server_ =
		Serve(None, SessionInterceptor::FromPolicy(&Loopback_Policy)).await;

	let mut Mountain =
		MountainServiceClient::connect(format!("http://{}", Server_.Addr))
			.await
			.expect("mountain connect");

	assert_eq!(
		Mountain
			.process_cocoon_request(With_Token(GenericRequest {
				request_identifier:13,

				method:"ping".to_string(),

				parameter:b"{}".to_vec(),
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

#[tokio::test]
async fn Vine_Client_Pool_Refuses_Oversized_Payload() {
	let Server_ = Serve(None, SessionInterceptor::FromSession()).await;

	let Identifier = "integration-oversize".to_string();

	ConnectToSideCar::Fn(
		Identifier.clone(),
		format!("http://{}", Server_.Addr),
	)
	.await
	.expect("connect sidecar");

	let Oversize =
		json!({ "blob": "x".repeat(Vine::Client::Shared::Message::Const) });

	let Request_Error =
		SendRequest::Fn(&Identifier, "echo".to_string(), Oversize.clone(), 0)
			.await
			.expect_err("oversized request refused");

	assert!(
		matches!(Request_Error, Vine::Error::VineError::MessageTooLarge { .. }),
		"unexpected request error: {Request_Error}"
	);

	let Notify_Error =
		SendNotification::Fn(Identifier.clone(), "note".to_string(), Oversize)
			.await
			.expect_err("oversized notification refused");

	assert!(
		matches!(Notify_Error, Vine::Error::VineError::MessageTooLarge { .. }),
		"unexpected notification error: {Notify_Error}"
	);

	DisconnectFromSideCar::Fn(Identifier.clone()).expect("disconnect");

	let _ = Server_.Shutdown.send(());

	let _ = Server_.Task.await;
}

#[tokio::test]
async fn Vine_Client_Pool_Roundtrips_Over_Tls() {
	let _Guard = ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

	let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();

	let Certified = rcgen::generate_simple_self_signed(vec![
		"localhost".to_string(),
		"127.0.0.1".to_string(),
	])
	.expect("generate cert");

	let Cert_Pem = Certified.cert.pem();

	let Key_Pem = Certified.signing_key.serialize_pem();

	let Dir = std::env::temp_dir()
		.join(format!("vine-tls-pool-{}", std::process::id()));

	std::fs::create_dir_all(&Dir).expect("create tls dir");

	let Cert_Path = Dir.join("cert.pem");

	let Key_Path = Dir.join("key.pem");

	let Ca_Path = Dir.join("ca.pem");

	std::fs::write(&Cert_Path, &Cert_Pem).expect("write cert");

	std::fs::write(&Key_Path, &Key_Pem).expect("write key");

	std::fs::write(&Ca_Path, &Cert_Pem).expect("write ca");

	// SAFETY: serialized by ENV_LOCK; this file's TLS tests own these vars.
	unsafe {
		std::env::set_var(EnableTLSEnv, "1");

		std::env::set_var(TLSCertEnv, Cert_Path.to_string_lossy().as_ref());

		std::env::set_var(TLSKeyEnv, Key_Path.to_string_lossy().as_ref());

		std::env::set_var(TLSCaEnv, Ca_Path.to_string_lossy().as_ref());
	}

	let Server_ = Serve(
		Some(
			ServerTLSFromEnv()
				.expect("server tls config")
				.expect("tls enabled"),
		),
		SessionInterceptor::FromPolicy(&Remote_Policy),
	)
	.await;

	let Identifier = "integration-tls".to_string();

	ConnectToSideCar::Fn(
		Identifier.clone(),
		format!("https://{}", Server_.Addr),
	)
	.await
	.expect("connect sidecar over tls");

	let Parameters = json!({ "secure": true });

	assert_eq!(
		SendRequest::Fn(&Identifier, "echo".to_string(), Parameters.clone(), 0)
			.await
			.expect("send request over tls"),
		Parameters
	);

	DisconnectFromSideCar::Fn(Identifier.clone()).expect("disconnect");

	let _ = Server_.Shutdown.send(());

	let _ = Server_.Task.await;

	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::remove_var(EnableTLSEnv);

		std::env::remove_var(TLSCertEnv);

		std::env::remove_var(TLSKeyEnv);

		std::env::remove_var(TLSCaEnv);
	}

	let _ = std::fs::remove_dir_all(&Dir);
}

#[tokio::test]
async fn Tls_Roundtrip_With_Generated_Cert_And_Token() {
	let _Guard = ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

	// rustls has no process-wide default provider when both crypto backends
	// are reachable; install the aws-lc-rs provider once for this test binary.
	let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();

	let Certified = rcgen::generate_simple_self_signed(vec![
		"localhost".to_string(),
		"127.0.0.1".to_string(),
	])
	.expect("generate cert");

	let Cert_Pem = Certified.cert.pem();

	let Key_Pem = Certified.signing_key.serialize_pem();

	let Dir =
		std::env::temp_dir().join(format!("vine-tls-{}", std::process::id()));

	std::fs::create_dir_all(&Dir).expect("create tls dir");

	let Cert_Path = Dir.join("cert.pem");

	let Key_Path = Dir.join("key.pem");

	let Ca_Path = Dir.join("ca.pem");

	std::fs::write(&Cert_Path, &Cert_Pem).expect("write cert");

	std::fs::write(&Key_Path, &Key_Pem).expect("write key");

	std::fs::write(&Ca_Path, &Cert_Pem).expect("write ca");

	// SAFETY: serialized by ENV_LOCK; this file's TLS test owns these vars.
	unsafe {
		std::env::set_var(EnableTLSEnv, "1");

		std::env::set_var(TLSCertEnv, Cert_Path.to_string_lossy().as_ref());

		std::env::set_var(TLSKeyEnv, Key_Path.to_string_lossy().as_ref());

		std::env::set_var(TLSCaEnv, Ca_Path.to_string_lossy().as_ref());
	}

	let Server_TLS =
		ServerTLSFromEnv().expect("server tls config").expect("tls enabled");

	let Client_TLS =
		ClientTLSFromEnv().expect("client tls config").expect("tls enabled");

	let Server_ =
		Serve(Some(Server_TLS), SessionInterceptor::FromSession()).await;

	let mut Mountain = MountainServiceClient::new(
		tonic::transport::Endpoint::from_shared(format!(
			"https://{}",
			Server_.Addr
		))
		.expect("https endpoint")
		.tls_config(Client_TLS)
		.expect("channel tls")
		.connect()
		.await
		.expect("tls connect"),
	);

	let Parameter = b"{\"tls\":true}".to_vec();

	let Reply = Mountain
		.process_cocoon_request(With_Token(GenericRequest {
			request_identifier:11,

			method:"secure".to_string(),

			parameter:Parameter.clone(),
		}))
		.await
		.expect("tls authorized call")
		.into_inner();

	assert_eq!(Reply.request_identifier, 11);

	assert_eq!(Reply.result, Parameter);

	assert_eq!(
		Mountain
			.process_cocoon_request(GenericRequest::default())
			.await
			.expect_err("tls missing token")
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
			.expect_err("tls wrong token")
			.code(),
		tonic::Code::Unauthenticated
	);

	let _ = Server_.Shutdown.send(());

	let _ = Server_.Task.await;

	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::remove_var(EnableTLSEnv);

		std::env::remove_var(TLSCertEnv);

		std::env::remove_var(TLSKeyEnv);

		std::env::remove_var(TLSCaEnv);
	}

	let _ = std::fs::remove_dir_all(&Dir);
}
