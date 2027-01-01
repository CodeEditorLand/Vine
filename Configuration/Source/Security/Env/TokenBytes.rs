//! # Vine::Security::Env::TokenBytes: generated token byte count
//!
//! ## Contract
//!
//! - `Const: usize = 32`: number of random bytes in a generated session token.
//!
//! ## Limits
//!
//! - A count only; `Token::GenerateToken::Fn` draws that many bytes.

/// Number of random bytes in a generated session token.
pub const Const: usize = 32;
