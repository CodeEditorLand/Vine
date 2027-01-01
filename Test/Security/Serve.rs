//! # Security::Serve: spawns a loopback stub server with an interceptor

/// Spawns a loopback stub server with `Interceptor` and returns its address
/// plus the shutdown sender and join handle.
pub(super) async fn Fn(
	Interceptor:SessionInterceptor,
) -> (
	SocketAddr,

	tokio::sync::oneshot::Sender<()>,

	tokio::task::JoinHandle<Result<(), tonic::transport::Error>>,
) {

	let Listener = tokio::net::TcpListener::bind("127.0.0.1:0")
		.await
		.expect("bind loopback");

	let Addr = Listener.local_addr().expect("local addr");

	let Incoming = tokio_stream::wrappers::TcpListenerStream::new(Listener);

	let (ShutdownTx, ShutdownRx) = tokio::sync::oneshot::channel::<()>();

	(
		Addr,

		ShutdownTx,

		tokio::spawn(async move {
			Server::builder()
				.add_service(InterceptedService::new(
					MountainServiceServer::new(Stub),

					Interceptor,
				))
				.serve_with_incoming_shutdown(Incoming, async {
					let _ = ShutdownRx.await;
				})
				.await
		}),
	)
}

use std::net::SocketAddr;

use tonic::{service::interceptor::InterceptedService, transport::Server};

use Vine::{
	Generated::mountain_service_server::MountainServiceServer,
	Server::Security::SessionInterceptor::SecuritySessionInterceptor as SessionInterceptor,
};

use super::Stub::Stub;
