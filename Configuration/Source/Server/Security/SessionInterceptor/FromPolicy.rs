//! # Vine::Server::Security::SessionInterceptor::FromPolicy: policy constructor
//!
//! ## Contract
//!
//! - `Fn(<Policy>) -> Struct`: builds an interceptor for a route policy with
//!   the process-wide session token; peer admission is decided by
//!   `Route::Security::Guard::Allows_Peer::Fn`.
//!
//! ## Limits
//!
//! - Copies the policy value; later policy changes do not affect it.

impl SecuritySessionInterceptor {
	/// Build an interceptor for a route policy: peer admission is decided by
	/// `Route::Security::Guard::Allows_Peer::Fn`.
	pub fn FromPolicy(Policy: &Route::Security::Policy::RoutePolicy) -> Self {
		Self {
			Token: Security::Token::SessionToken::Fn().to_string(),

			Policy: *Policy,
		}
	}
}

use super::SecuritySessionInterceptor;
use crate::{Route, Security};
