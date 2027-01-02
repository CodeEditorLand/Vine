//! # Vine::Server::Security::SessionInterceptor::FromSession: session constructor
//!
//! ## Contract
//!
//! - `Fn() -> Struct`: builds an interceptor from the process-wide session
//!   token with the loopback-only policy.
//!
//! ## Limits
//!
//! - Reads `Security::Token::SessionToken::Fn()` once at construction.

impl SecuritySessionInterceptor {
	/// Build an interceptor from the process-wide session token (loopback
	/// only).
	pub fn FromSession() -> Self {
		Self {
			Token: Security::Token::SessionToken::Fn().to_string(),

			Policy: Route::Security::Policy::LoopbackPolicy::Const,
		}
	}
}

use super::SecuritySessionInterceptor;
use crate::{Route, Security};
