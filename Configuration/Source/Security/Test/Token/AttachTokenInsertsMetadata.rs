//! # Vine::Security::Test::Token::AttachTokenInsertsMetadata: attaching the token inserts the expected metadata value

use super::super::super::Env::AuthTokenMetadataKey::Const as AuthTokenMetadataKey;

use super::super::super::Token::AttachToken::Fn as AttachToken;

use super::super::super::Token::SessionToken::Fn as SessionToken;

use super::super::super::Token::TokensMatch::Fn as TokensMatch;

/// Attaching the token inserts the expected metadata value.
#[test]
fn Fn() {
	let mut Request = tonic::Request::new(());

	AttachToken(&mut Request).expect("token attaches");

	assert!(TokensMatch(
		Request
			.metadata()
			.get(AuthTokenMetadataKey)
			.expect("metadata present")
			.to_str()
			.expect("ascii value"),
		SessionToken()
	));
}
