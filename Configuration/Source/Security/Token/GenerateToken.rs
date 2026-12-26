//! # Vine::Security::Token::GenerateToken: fresh random token
//!
//! ## Contract
//!
//! - `Fn() -> String`: generate a fresh session token from 32 random bytes,
//!   hex-encoded.
//!
//! ## Limits
//!
//! - Panics only if the system random source is unavailable.

/// Generate a fresh session token from 32 random bytes, hex-encoded.
pub fn Fn() -> String {

	let mut Bytes = [0u8; TokenBytes::Const];

	ring::rand::SystemRandom::new()
		.fill(&mut Bytes)
		.expect("system random source is available");

	Hosted::Hex::Fn(&Bytes)
}

use ring::rand::SecureRandom;

use super::super::Env::TokenBytes;
