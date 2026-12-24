//! # Vine::Security::Test::Token::TokenComparisonRejectsMismatches: token comparison accepts the exact token and rejects empty or changed values

use super::super::super::Token::GenerateToken::Fn as GenerateToken;

use super::super::super::Token::TokensMatch::Fn as TokensMatch;

/// Token comparison accepts the exact token and rejects empty or changed
/// values.
#[test]
fn Fn() {
	let Token = GenerateToken();

	assert!(TokensMatch(&Token, &Token));

	assert!(!TokensMatch("", &Token));

	assert!(!TokensMatch(&Token, ""));

	let mut Wrong = Token.clone();

	Wrong.pop();

	Wrong.push(if Token.ends_with('0') { '1' } else { '0' });

	assert!(!TokensMatch(&Wrong, &Token));

	assert!(!TokensMatch("short", &Token));
}
