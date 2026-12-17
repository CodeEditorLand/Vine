//! # Transfer::Bytes: arbitrary binary content survives the codec
//!
//! ## What this is
//!
//! A round trip of `ReadFileResponse.Content` through the generated protobuf
//! codec. `Content` is `bytes`; it is never decoded as text.
//!
//! ## Why it exists
//!
//! `Encoding` is a separate declaration. A consumer that decodes `Content` as
//! UTF-8 and re-encodes it corrupts every non-text file, and a JSON number
//! array on the binary path copies the payload several times. The wire field is
//! bytes; this module proves the codec preserves them exactly.
//!
//! ## What it refuses
//!
//! - A text interpretation: the round trip compares bytes, not strings.

use prost::Message;

use super::TransferError;

use crate::Generated::ReadFileResponse;

/// Encode and decode `Content` through the generated codec, returning the bytes
/// the peer would read.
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

	#[test]
	fn EmptyContentSurvives() {
		assert_eq!(RoundTrip(&[]), Ok(Vec::new()));
	}

	#[test]
	fn EveryByteValueSurvives() {
		let All:Vec<u8> = (0..=255u8).collect();

		assert_eq!(RoundTrip(&All), Ok(All));
	}

	#[test]
	fn BinaryThatIsNotUtf8Survives() {
		// 0xFF is never valid UTF-8; a text path would replace it.
		let Content = vec![0x00, 0x80, 0xFF, 0xC3, 0x28];

		assert_eq!(RoundTrip(&Content), Ok(Content));
	}

	#[test]
	fn LargeContentSurvives() {
		let Content:Vec<u8> =
			(0..1024 * 1024).map(|Index| (Index % 251) as u8).collect();

		assert_eq!(RoundTrip(&Content), Ok(Content));
	}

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
