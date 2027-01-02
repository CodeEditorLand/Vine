//! # Vine::Server::Security::SessionInterceptor::ImplInterceptor: tonic interceptor
//!
//! ## Contract
//!
//! - Implements `tonic::service::Interceptor::call`: rejects a request whose
//!   peer address is missing (`PermissionDenied`), whose peer is not admitted
//!   by `Route::Security::Guard::Allows_Peer::Fn` (`PermissionDenied`), whose
//!   `x-vine-auth-token` metadata is missing (`Unauthenticated`) or whose token
//!   does not match `Security::Token::TokensMatch::Fn` (`Unauthenticated`).
//!
//! ## Limits
//!
//! - Does not log or echo the token.

impl Interceptor for SecuritySessionInterceptor {
	fn call(&mut self, Request_: Request<()>) -> Result<Request<()>, Status> {
		let Some(Remote) = Request_.remote_addr() else {
			return Err(Status::permission_denied(
				"Vine gRPC request rejected: peer address unknown; loopback required",
			));
		};

		if !Route::Security::Guard::Allows_Peer::Fn(&self.Policy, Remote.ip()) {
			return Err(Status::permission_denied(
				"Vine gRPC request rejected: caller is not allowed by the route \
				 policy",
			));
		}

		let Some(Provided) = Request_
			.metadata()
			.get(Security::Env::AuthTokenMetadataKey::Const)
			.and_then(|Value| Value.to_str().ok())
		else {
			return Err(Status::unauthenticated(
				"Vine gRPC request rejected: missing session token",
			));
		};

		if !Security::Token::TokensMatch::Fn(Provided, &self.Token) {
			return Err(Status::unauthenticated(
				"Vine gRPC request rejected: invalid session token",
			));
		}

		Ok(Request_)
	}
}

use tonic::{Request, Status, service::Interceptor};

use super::SecuritySessionInterceptor;
use crate::{Route, Security};
