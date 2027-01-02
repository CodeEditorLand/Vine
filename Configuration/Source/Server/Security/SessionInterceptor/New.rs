//! # Vine::Server::Security::SessionInterceptor::New: explicit-token constructor
//!
//! ## Contract
//!
//! - `Fn(<Token>) -> Struct`: builds an interceptor for an explicit session
//!   token with the loopback-only policy.
//!
//! ## Limits
//!
//! - The caller owns the token string; no validation is performed here.

impl SecuritySessionInterceptor {
	/// Build an interceptor for an explicit session token (loopback only).
	pub fn New(Token: String) -> Self {
		Self { Token, Policy: Route::Security::Policy::LoopbackPolicy::Const }
	}
}

use super::SecuritySessionInterceptor;
use crate::Route;
