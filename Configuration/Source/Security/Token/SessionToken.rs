//! # Vine::Security::Token::SessionToken: the process-wide session secret
//!
//! ## Contract
//!
//! - `Fn() -> &'static str`: the process-wide per-session shared secret. Read
//!   from `Env::AuthTokenEnv::Const` when present and non-empty; otherwise
//!   generated at runtime and cached for the process lifetime.
//!
//! ## Limits
//!
//! - Never logged or included in an error message.

/// The process-wide per-session shared secret.
///
/// Reads `VINE_AUTH_TOKEN` when it is set and non-empty; otherwise generates
/// and caches a token. The value is never logged.
pub fn Fn() -> &'static str {

	Store::Const.get_or_init(|| {
		match Hosted::Environment::Read::String(AuthTokenEnv::Const) {
			Some(Value) if !Value.trim().is_empty() => Value.trim().to_string(),

			_ => GenerateToken::Fn(),
		}
	})
}

use super::{super::Env::AuthTokenEnv, GenerateToken, Store};
