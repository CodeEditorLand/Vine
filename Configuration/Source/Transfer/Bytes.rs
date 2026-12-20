//! # Vine::Transfer::Bytes: arbitrary binary content survives the codec
//!
//! ## Contract
//!
//! - `RoundTrip(<Content>) -> Result<Vec<u8>, TransferError>`: encodes a
//!   `ReadFileResponse` carrying `Content` with an empty `encoding`, decodes
//!   it, and returns the decoded `content` bytes.
//! - `MUST` preserve every byte value, including invalid UTF-8, without text
//!   conversion.
//! - Refuses a codec decode failure: returns `TransferError::Codec` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not apply or validate `Encoding`; it is encoded empty and ignored on
//!   return.
//! - Does not verify that encoding and decoding are symmetric beyond returning
//!   the decoded bytes.
//!
//! Because: a text path corrupts non-UTF-8 bytes and a JSON number array copies
//! the payload several times; the wire field is bytes.

use prost::Message;

use super::TransferError;

use crate::Generated::ReadFileResponse;

/// Encode and decode `Content` through the generated codec, returning the bytes
/// the peer would read.
///
/// # Errors
///
/// Returns `TransferError::Codec` when decoding the encoded `ReadFileResponse`
/// fails.
pub fn RoundTrip(Content:&[u8]) -> Result<Vec<u8>, TransferError> {

	let Frame =
		ReadFileResponse { content:Content.to_vec(), encoding:String::new() };

	let Encoded = Frame.encode_to_vec();

	let Decoded = ReadFileResponse::decode(&Encoded[..])
		.map_err(|Error| TransferError::Codec(Error.to_string()))?;

	Ok(Decoded.content)
}

#[cfg(test)]
mod Tests {
	use super::*;

	/// Empty content round-trips to empty content.
	#[test]
	fn EmptyContentSurvives() {
		assert_eq!(RoundTrip(&[]), Ok(Vec::new()));
	}

	/// Every byte value from 0 to 255 survives the round trip.
	#[test]
	fn EveryByteValueSurvives() {
		let All:Vec<u8> = (0..=255u8).collect();

		assert_eq!(RoundTrip(&All), Ok(All));
	}

	/// Binary that is not valid UTF-8 survives unchanged.
	#[test]
	fn BinaryThatIsNotUtf8Survives() {
		// 0xFF is never valid UTF-8; a text path would replace it.
		let Content = vec![0x00, 0x80, 0xFF, 0xC3, 0x28];

		assert_eq!(RoundTrip(&Content), Ok(Content));
	}

	/// One mebibyte of patterned binary content survives the round trip.
	#[test]
	fn LargeContentSurvives() {
		let Content:Vec<u8> =
			(0..1024 * 1024).map(|Index| (Index % 251) as u8).collect();

		assert_eq!(RoundTrip(&Content), Ok(Content));
	}

	/// The `encoding` field does not rewrite the `content` bytes.
	#[test]
	fn EncodingIsNotAppliedToContent() {
		let Frame = ReadFileResponse {
			content:vec![0xFF, 0xFE],

			encoding:"utf-8".to_string(),
		};

		let Encoded = Frame.encode_to_vec();

		let Decoded = ReadFileResponse::decode(&Encoded[..]).expect("decodes");

		// The declared encoding did not rewrite the bytes.
		assert_eq!(Decoded.content, vec![0xFF, 0xFE]);

		assert_eq!(Decoded.encoding, "utf-8");
	}
}
