//! # Integration::Serve: spawns the stub services on one loopback router

/// Serves the Mountain and Cocoon stubs behind `Interceptor` on loopback.
pub(super) async fn Fn(
	TLS:Option<ServerTlsConfig>,

	Interceptor:SessionInterceptor,
) -> Served {

	let Listener = tokio::net::TcpListener::bind("127.0.0.1:0")
		.await
		.expect("bind loopback");

	let Addr = Listener.local_addr().expect("local addr");

	let Incoming = tokio_stream::wrappers::TcpListenerStream::new(Listener);

	let (Shutdown, ShutdownRx) = tokio::sync::oneshot::channel::<()>();

	let Cocoon_Calls = Arc::new(AtomicUsize::new(0));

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

use std::sync::{Arc, atomic::AtomicUsize};

use tonic::{
	service::interceptor::InterceptedService,
	transport::{Server, ServerTlsConfig},
};

use Vine::{
	Generated::{
		cocoon_service_server::CocoonServiceServer,
		mountain_service_server::MountainServiceServer,
	},
	Server::Security::SessionInterceptor::SecuritySessionInterceptor as SessionInterceptor,
};

use super::{
	CocoonStub::CocoonStub,
	MountainStub::MountainStub,
	Served::Served,
};
