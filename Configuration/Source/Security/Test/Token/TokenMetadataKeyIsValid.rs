//! # Vine::Security::Test::Token::TokenMetadataKeyIsValid: the metadata key is a valid lowercase gRPC header name

/// The metadata key is a valid lowercase gRPC header name.
#[test]
fn Fn() {

	assert_eq!(
		tonic::metadata::MetadataKey::<tonic::metadata::Ascii>::from_static(
			AuthTokenMetadataKey,
		)
		.as_str(),

		"x-vine-auth-token"
	);
}

use super::super::super::Env::AuthTokenMetadataKey::Const as AuthTokenMetadataKey;
