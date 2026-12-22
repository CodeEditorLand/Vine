//! # Vine::Server::Security: request authentication interceptor
//!
//! ## Contract
//!
//! - `SessionInterceptor`: a tonic `Interceptor` that rejects every request
//!   whose peer address is missing (`PermissionDenied`) or non-loopback under a
//!   loopback-only policy (`PermissionDenied`) and every request whose
//!   `x-vine-auth-token` metadata is missing or does not match the session
//!   token (`Unauthenticated`).
//! - `SessionInterceptor::FromSession()`: builds the interceptor from
//!   `Security::SessionToken()` with the loopback-only policy; `New(<Token>)`
//!   accepts an explicit token; `FromPolicy(<Policy>)` uses the session token
//!   and allows non-loopback peers only for a `Route::Transport::Remote` policy
//!   (`!Policy.LoopbackOnly`).
//! - `MUST NOT` log or echo the token in a status message.
//!
//! ## Limits
//!
//! - Does not authorize per-method capabilities; every authenticated caller may
//!   call every service on the server.
//! - Relies on tonic populating `TcpConnectInfo`; a transport without peer
//!   address information is rejected fail-closed.
//! - TLS is configured by the caller (`Security::ServerTLSFromEnv`), not here;
//!   a `Remote` policy's TLS requirement is checked by `Route::Assert_Bind`.

use tonic::{Request, Status, service::Interceptor};

use crate::Security;

/// Rejects unauthenticated and (by policy) non-loopback gRPC requests.
#[derive(Clone, Debug)]
pub struct SessionInterceptor {

	Token:String,

	Allow_Remote:bool,
}

impl SessionInterceptor {

	/// Build an interceptor for an explicit session token (loopback only).
	pub fn New(Token:String) -> Self { Self { Token, Allow_Remote:false } }

	/// Build an interceptor from the process-wide session token (loopback
	/// only).
	pub fn FromSession() -> Self {
		Self { Token:Security::SessionToken().to_string(), Allow_Remote:false }
	}

	/// Build an interceptor for a route policy: non-loopback peers are allowed
	/// only when the policy is not loopback-only (`Route::Transport::Remote`).
	pub fn FromPolicy(Policy:&crate::Route::Policy) -> Self {
		Self {
			Token:Security::SessionToken().to_string(),

			Allow_Remote:!Policy.LoopbackOnly,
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

		if !Remote.ip().is_loopback() && !self.Allow_Remote {
			return Err(Status::permission_denied(
				"Vine gRPC request rejected: caller is not on loopback",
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
