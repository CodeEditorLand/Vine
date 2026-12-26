//! # Vine::Security::Test::Token::AttachTokenInsertsMetadata: attaching the token inserts the expected metadata value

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

use super::super::super::{
	Env::AuthTokenMetadataKey::Const as AuthTokenMetadataKey,
	Token::{
		AttachToken::Fn as AttachToken,
		SessionToken::Fn as SessionToken,
		TokensMatch::Fn as TokensMatch,
	},
};
