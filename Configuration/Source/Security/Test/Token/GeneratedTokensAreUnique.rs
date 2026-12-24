//! # Vine::Security::Test::Token::GeneratedTokensAreUnique: two generated tokens differ (32 random bytes)

use super::super::super::Token::GenerateToken::Fn as GenerateToken;

/// Two generated tokens differ (32 random bytes).
#[test]
fn Fn() {
	assert_ne!(GenerateToken(), GenerateToken());
}
