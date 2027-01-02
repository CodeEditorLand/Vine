//! # Vine::Server::Security::SessionInterceptor: request authentication
//!
//! ## Contract
//!
//! - `SecuritySessionInterceptor`: rejects unauthenticated and (by policy)
//!   non-loopback gRPC requests.
//! - `New(<Token>)`: builds an interceptor for an explicit session token
//!   (loopback only).
//! - `FromSession()`: builds an interceptor from the process-wide session token
//!   (loopback only).
//! - `FromPolicy(<Policy>)`: builds an interceptor for a route policy; peer
//!   admission is decided by `Route::Security::Guard::Allows_Peer::Fn`.
//! - `ImplInterceptor`: rejects a missing peer, a disallowed peer, a missing
//!   token or a mismatched token.
//! - Classification: operational request interceptor (auth state/mechanism),
//!   not a Container row.
//!
//! ## Limits
//!
//! - Does not log or echo the token in a status message.

/// Rejects unauthenticated and (by policy) non-loopback gRPC requests.
#[derive(Clone, Debug)]
pub struct SecuritySessionInterceptor {
	Token: String,

	Policy: Route::Security::Policy::RoutePolicy,
}

/// Type alias for the interceptor struct.
pub type Struct = SecuritySessionInterceptor;

pub mod FromPolicy;

pub mod FromSession;

pub mod ImplInterceptor;

pub mod New;

#[cfg(test)]
mod Tests {
	fn RequestWithPeer(
		Remote: Option<SocketAddr>,

		Token: Option<&str>,
	) -> tonic::Request<()> {
		let mut Request_ = tonic::Request::new(());

		Request_.extensions_mut().insert(TcpConnectInfo {
			local_addr: Some("127.0.0.1:50051".parse().unwrap()),

			remote_addr: Remote,
		});

		if let Some(Token) = Token {
			let Value =
				tonic::metadata::MetadataValue::try_from(Token).unwrap();

			Request_
				.metadata_mut()
				.insert(Security::Env::AuthTokenMetadataKey::Const, Value);
		}

		Request_
	}

	fn Loopback() -> Option<SocketAddr> {
		Some("127.0.0.1:55000".parse().unwrap())
	}

	/// A loopback request carrying the right token is accepted.
	#[test]
	fn AcceptsAuthenticatedLoopbackRequest() {
		let mut Interceptor =
			SecuritySessionInterceptor::New("session-secret".to_string());

		assert!(
			Interceptor
				.call(RequestWithPeer(Loopback(), Some("session-secret")))
				.is_ok()
		);
	}

	/// Missing token metadata is refused with `Unauthenticated`.
	#[test]
	fn RejectsMissingToken() {
		let mut Interceptor =
			SecuritySessionInterceptor::New("session-secret".to_string());

		assert_eq!(
			Interceptor
				.call(RequestWithPeer(Loopback(), None))
				.expect_err("missing token must be refused")
				.code(),
			tonic::Code::Unauthenticated
		);
	}

	/// A wrong token is refused with `Unauthenticated`.
	#[test]
	fn RejectsWrongToken() {
		let mut Interceptor =
			SecuritySessionInterceptor::New("session-secret".to_string());

		assert_eq!(
			Interceptor
				.call(RequestWithPeer(Loopback(), Some("wrong-secret")))
				.expect_err("wrong token must be refused")
				.code(),
			tonic::Code::Unauthenticated
		);
	}

	/// A non-loopback peer is refused even with the right token.
	#[test]
	fn RejectsRemotePeer() {
		let mut Interceptor =
			SecuritySessionInterceptor::New("session-secret".to_string());

		assert_eq!(
			Interceptor
				.call(RequestWithPeer(
					{
						let Eliminated: Option<SocketAddr> =
							Some("192.168.1.20:55000".parse().unwrap());

						Eliminated
					},
					Some("session-secret")
				))
				.expect_err("remote peer must be refused")
				.code(),
			tonic::Code::PermissionDenied
		);
	}

	/// A request with no peer address is refused fail-closed.
	#[test]
	fn RejectsUnknownPeer() {
		let mut Interceptor =
			SecuritySessionInterceptor::New("session-secret".to_string());

		assert_eq!(
			Interceptor
				.call(RequestWithPeer(None, Some("session-secret")))
				.expect_err("unknown peer must be refused")
				.code(),
			tonic::Code::PermissionDenied
		);
	}

	use std::net::SocketAddr;

	use tonic::{service::Interceptor, transport::server::TcpConnectInfo};

	use super::*;
	use crate::Security;
}

use crate::Route;
