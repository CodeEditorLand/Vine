//! # Vine::Server::Security: request authentication interceptor
//!
//! ## Contract
//!
//! - `SessionInterceptor`: a tonic `Interceptor` that rejects every request
//!   whose peer address is missing (`PermissionDenied`) or is not admitted by
//!   the route policy (`PermissionDenied`) and every request whose
//!   `x-vine-auth-token` metadata is missing or does not match the session
//!   token (`Unauthenticated`).
//! - `SessionInterceptor::FromSession()`: builds the interceptor from
//!   `Security::SessionToken()` with the loopback-only policy; `New(<Token>)`
//!   accepts an explicit token; `FromPolicy(<Policy>)` uses the session token
//!   and decides peer admission through `Route::Allows_Peer` (non-loopback
//!   peers only for a `Remote` policy with `TLS=Required` and
//!   `!LoopbackOnly`).
//! - `MUST NOT` log or echo the token in a status message.
//!
//! ## Limits
//!
//! - Does not authorize per-method capabilities; every authenticated caller may
//!   call every service on the server.
//! - Relies on tonic populating `TcpConnectInfo` (or
//!   `TlsConnectInfo<TcpConnectInfo>`); a transport without peer address
//!   information is rejected fail-closed.
//! - TLS is configured by the caller (`Security::ServerTLSFromEnv`), not here;
//!   a `Remote` policy's TLS requirement is checked by `Route::Assert_Bind`.

use tonic::{Request, Status, service::Interceptor};

use crate::{Route, Security};

/// Rejects unauthenticated and (by policy) non-loopback gRPC requests.
#[derive(Clone, Debug)]
pub struct SessionInterceptor {
	Token:String,

	Policy:Route::Policy,
}

impl SessionInterceptor {
	/// Build an interceptor for an explicit session token (loopback only).
	pub fn New(Token:String) -> Self {
		Self { Token, Policy:Route::Loopback_Policy }
	}

	/// Build an interceptor from the process-wide session token (loopback
	/// only).
	pub fn FromSession() -> Self {
		Self {
			Token:Security::SessionToken().to_string(),

			Policy:Route::Loopback_Policy,
		}
	}

	/// Build an interceptor for a route policy: peer admission is decided by
	/// `Route::Allows_Peer`.
	pub fn FromPolicy(Policy:&Route::Policy) -> Self {
		Self {
			Token:Security::SessionToken().to_string(),

			Policy:*Policy,
		}
	}
}

impl Interceptor for SessionInterceptor {
	fn call(&mut self, Request_:Request<()>) -> Result<Request<()>, Status> {
		let Some(Remote) = Request_.remote_addr() else {
			return Err(Status::permission_denied(
				"Vine gRPC request rejected: peer address unknown; loopback required",
			));
		};

		if !Route::Allows_Peer(&self.Policy, Remote.ip()) {
			return Err(Status::permission_denied(
				"Vine gRPC request rejected: caller is not allowed by the route \
				 policy",
			));
		}

		let Provided = Request_
			.metadata()
			.get(Security::AuthTokenMetadataKey)
			.and_then(|Value| Value.to_str().ok());

		let Some(Provided) = Provided else {
			return Err(Status::unauthenticated(
				"Vine gRPC request rejected: missing session token",
			));
		};

		if !Security::TokensMatch(Provided, &self.Token) {
			return Err(Status::unauthenticated(
				"Vine gRPC request rejected: invalid session token",
			));
		}

		Ok(Request_)
	}
}

#[cfg(test)]
mod Tests {
	use std::net::SocketAddr;

	use tonic::transport::server::TcpConnectInfo;

	use super::*;

	fn RequestWithPeer(
		Remote:Option<SocketAddr>,

		Token:Option<&str>,
	) -> Request<()> {
		let mut Request_ = Request::new(());

		Request_.extensions_mut().insert(TcpConnectInfo {
			local_addr:Some("127.0.0.1:50051".parse().unwrap()),

			remote_addr:Remote,
		});

		if let Some(Token) = Token {
			let Value =
				tonic::metadata::MetadataValue::try_from(Token).unwrap();

			Request_
				.metadata_mut()
				.insert(Security::AuthTokenMetadataKey, Value);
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
			SessionInterceptor::New("session-secret".to_string());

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
			SessionInterceptor::New("session-secret".to_string());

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
			SessionInterceptor::New("session-secret".to_string());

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
			SessionInterceptor::New("session-secret".to_string());

		assert_eq!(
			Interceptor
				.call(RequestWithPeer(
					{
						let Eliminated:Option<SocketAddr> =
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
			SessionInterceptor::New("session-secret".to_string());

		assert_eq!(
			Interceptor
				.call(RequestWithPeer(None, Some("session-secret")))
				.expect_err("unknown peer must be refused")
				.code(),
			tonic::Code::PermissionDenied
		);
	}
}
