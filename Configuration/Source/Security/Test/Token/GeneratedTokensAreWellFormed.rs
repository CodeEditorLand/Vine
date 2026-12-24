//! # Vine::Security::Test::Token::GeneratedTokensAreWellFormed: a generated token is 64 lowercase hex characters and never empty

use super::super::super::Env::TokenBytes::Const as TokenBytes;

use super::super::super::Token::GenerateToken::Fn as GenerateToken;

/// A generated token is 64 lowercase hex characters and never empty.
#[test]
fn Fn() {
	let Token = GenerateToken();

	assert_eq!(Token.len(), TokenBytes * 2);

	assert!(
		Token
			.chars()
			.all(|C| C.is_ascii_hexdigit() && !C.is_ascii_uppercase())
	);

	assert!(!Token.is_empty());
}
