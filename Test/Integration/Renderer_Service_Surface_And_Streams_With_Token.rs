//! # Integration::Renderer_Service_Surface_And_Streams_With_Token: the renderer service surface, events and streamed requests work with a token

#[tokio::test]
async fn Fn() {
	let Listener = tokio::net::TcpListener::bind("127.0.0.1:0")
		.await
		.expect("bind loopback");

	let Addr = Listener.local_addr().expect("local addr");

	let Incoming = tokio_stream::wrappers::TcpListenerStream::new(Listener);

	let (Shutdown, ShutdownRx) = tokio::sync::oneshot::channel::<()>();

	let Calls = Arc::new(AtomicUsize::new(0));

	let Notifications = Arc::new(AtomicUsize::new(0));

	let Cancels = Arc::new(AtomicUsize::new(0));

	let Stub = RendererStub {
		Calls: Calls.clone(),

		Notifications: Notifications.clone(),

		Cancels: Cancels.clone(),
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
			request_identifier: 5,

			method: "file:stat".to_string(),

			parameter: Parameter.clone(),
		}))
		.await
		.expect("renderer call")
		.into_inner();

	assert_eq!(Reply.request_identifier, 5);

	assert_eq!(Reply.result, Parameter);

	assert!(Reply.error.is_none());

	Client
		.notify(With_Token(GenericNotification {
			method: "sky:event".to_string(),

			parameter: b"[]".to_vec(),
		}))
		.await
		.expect("renderer notify");

	Client
		.cancel(With_Token(CancelOperationRequest {
			request_identifier_to_cancel: 5,
		}))
		.await
		.expect("renderer cancel");

	assert_eq!(Calls.load(Ordering::Relaxed), 1);

	assert_eq!(Notifications.load(Ordering::Relaxed), 1);

	assert_eq!(Cancels.load(Ordering::Relaxed), 1);

	// OpenStream: one Request envelope yields one Response envelope on the
	// same ChannelID with the request id echoed.
	let Request_Frame = Envelope {
		channel_id: 9,

		payload: Some(Vine::Generated::envelope::Payload::Request(
			GenericRequest {
				request_identifier: 11,

				method: "file:stat".to_string(),

				parameter: b"{}".to_vec(),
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
			method: "sky://output/*".to_string(),

			parameter: Vec::new(),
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

use std::sync::{
	Arc,
	atomic::{AtomicUsize, Ordering},
};

use tonic::{service::interceptor::InterceptedService, transport::Server};
use Vine::{
	Generated::{
		CancelOperationRequest,
		Envelope,
		GenericNotification,
		GenericRequest,
		renderer_service_client::RendererServiceClient,
		renderer_service_server::RendererServiceServer,
	},
	Server::Security::SessionInterceptor::SecuritySessionInterceptor as SessionInterceptor,
};

use super::{RendererStub::RendererStub, With_Token::Fn as With_Token};
