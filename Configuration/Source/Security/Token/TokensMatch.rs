//! # Vine::Security::Token::TokensMatch: constant-time comparison
//!
//! ## Contract
//!
//! - `Fn(Provided, Expected) -> bool`: constant-time comparison of a provided
//!   token and the expected token; false when either is empty.
//!
//! ## Limits
//!
//! - Does not log or format either token.

/// Constant-time comparison of a provided token and the expected token.
pub fn Fn(Provided: &str, Expected: &str) -> bool {
	if Provided.is_empty() || Expected.is_empty() {
		return false;
	}

	use subtle::ConstantTimeEq;

	bool::from(Provided.as_bytes().ct_eq(Expected.as_bytes()))
}
