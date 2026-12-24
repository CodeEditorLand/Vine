//! # Vine::Security::Test::Token::TokenComparisonRequiresExactBytes: token comparison requires exact bytes

use super::super::super::Token::GenerateToken::Fn as GenerateToken;

use super::super::super::Token::TokensMatch::Fn as TokensMatch;

/// Token comparison requires exact bytes: padding, case change, longer
/// value and non-ASCII input are all rejected.
#[test]
fn Fn() {
	let Token = GenerateToken();

	assert!(TokensMatch(&Token, &Token));

	assert!(!TokensMatch(&format!(" {Token}"), &Token));

	assert!(!TokensMatch(&format!("{Token} "), &Token));

	assert!(!TokensMatch(&Token.to_uppercase(), &Token));

	assert!(!TokensMatch(&format!("{Token}0"), &Token));

	assert!(!TokensMatch(&format!("0{Token}"), &Token));

	assert!(!TokensMatch("tökén", &Token));
}
