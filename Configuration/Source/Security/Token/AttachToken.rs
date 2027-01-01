//! # Vine::Security::Token::AttachToken: attach the token to a request
//!
//! ## Contract
//!
//! - `Fn(<Request>) -> Result<(), VineError>`: attaches `SessionToken::Fn()` as
//!   request metadata.
//!
//! ## Limits
//!
//! - Does not retry or validate the peer.

/// Attach the session token to an outbound gRPC request.
pub fn Fn<T>(Request:&mut tonic::Request<T>) -> Result<(), VineError> {

	let Value = tonic::metadata::MetadataValue::try_from(SessionToken::Fn())
		.map_err(|_| {
			VineError::RPCError(
				"failed to encode the Vine session token metadata".to_string(),
			)
		})?;

	Request.metadata_mut().insert(AuthTokenMetadataKey::Const, Value);

	Ok(())
}

use super::{super::Env::AuthTokenMetadataKey, SessionToken};

use crate::Error::VineError::ErrorVineError as VineError;
