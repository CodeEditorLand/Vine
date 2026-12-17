//! # Transfer::Envelope: presence, method length and whole-message size
//!
//! ## What this is
//!
//! The admission checks every outbound envelope must pass before it reaches a
//! queue: exactly one `payload` arm, a method name of 1..=128 **bytes**, and an
//! encoded message no larger than the selected ceiling.
//!
//! ## Why it exists
//!
//! The unary path validated the JSON parameter bytes only. The streaming path
//! serialised the whole envelope separately, so a payload at the limit could
//! still produce an over-limit frame once the method, identifiers and oneof tag
//! were added. This module measures what actually crosses the wire.
//!
//! ## What it refuses
//!
//! - An envelope with no payload arm: silently skipping it hides a sender bug.
//! - A method measured in characters: `len()` is bytes, and the message now
//!   says so.

use prost::Message;

use super::TransferError;

use crate::Generated::{Envelope, envelope::Payload};

/// The longest method name accepted on the wire, in bytes.
pub const MaxMethodBytes:usize = 128;

/// Which arm an envelope carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PayloadKind {

	Notification,

	Request,

	Response,

	Cancel,
}

/// Classify the envelope's payload, refusing an unset one.
pub fn KindOf(Frame:&Envelope) -> Result<PayloadKind, TransferError> {

	match &Frame.payload {
		Some(Payload::Notification(_)) => Ok(PayloadKind::Notification),

		Some(Payload::Request(_)) => Ok(PayloadKind::Request),

		Some(Payload::Response(_)) => Ok(PayloadKind::Response),

		Some(Payload::Cancel(_)) => Ok(PayloadKind::Cancel),

		None => Err(TransferError::UnsetPayload),
	}
}

/// Validate a method name by its byte length.
pub fn ValidateMethod(Method:&str) -> Result<(), TransferError> {

	let Length = Method.len();

	if Length == 0 || Length > MaxMethodBytes {
		Err(TransferError::MethodLength(Length))
	} else {
		Ok(())
	}
}

/// Measure the encoded envelope and refuse one above `Max`.
pub fn ValidateWholeMessage(
	Frame:&Envelope,

	Max:usize,
) -> Result<usize, TransferError> {

	let Actual = Frame.encoded_len();

	if Actual > Max {
		Err(TransferError::WholeMessageTooLarge { Actual, Max })
	} else {
		Ok(Actual)
	}
}

/// The complete preflight: a set payload and a bounded encoded size.
pub fn Validate(
	Frame:&Envelope,

	Max:usize,
) -> Result<(PayloadKind, usize), TransferError> {

	let PayloadKind = KindOf(Frame)?;

	let Actual = ValidateWholeMessage(Frame, Max)?;

	Ok((PayloadKind, Actual))
}

#[cfg(test)]
mod Tests {

	use super::*;

	use crate::Generated::{
		CancelOperationRequest,
		GenericNotification,
		GenericRequest,
		GenericResponse,
	};

	fn Notification(Method:&str, Parameter:Vec<u8>) -> Envelope {
		Envelope {
			payload:Some(Payload::Notification(GenericNotification {
				method:Method.to_string(),

				parameter:Parameter,
			})),

			channel_id:0,
		}
	}

	#[test]
	fn UnsetPayloadIsRefused() {
		let Frame = Envelope { payload:None, channel_id:0 };

		assert_eq!(KindOf(&Frame), Err(TransferError::UnsetPayload));

		assert_eq!(Validate(&Frame, 1024), Err(TransferError::UnsetPayload));
	}

	#[test]
	fn EveryArmIsRecognised() {
		let NotificationFrame = Notification("m", Vec::new());

		assert_eq!(KindOf(&NotificationFrame), Ok(PayloadKind::Notification));

		let RequestFrame = Envelope {
			payload:Some(Payload::Request(GenericRequest {
				request_identifier:1,

				method:"m".into(),

				parameter:Vec::new(),
			})),

			channel_id:0,
		};

		assert_eq!(KindOf(&RequestFrame), Ok(PayloadKind::Request));

		let ResponseFrame = Envelope {
			payload:Some(Payload::Response(GenericResponse {
				request_identifier:1,

				result:Vec::new(),

				error:None,
			})),

			channel_id:0,
		};

		assert_eq!(KindOf(&ResponseFrame), Ok(PayloadKind::Response));

		let CancelFrame = Envelope {
			payload:Some(Payload::Cancel(CancelOperationRequest {
				request_identifier_to_cancel:1,
			})),

			channel_id:0,
		};

		assert_eq!(KindOf(&CancelFrame), Ok(PayloadKind::Cancel));
	}

	#[test]
	fn MethodLengthIsMeasuredInBytes() {
		// 65 characters, 130 bytes: a character count would accept it.
		let Method = "e".repeat(65);

		let Multibyte = "é".repeat(65);

		assert_eq!(Multibyte.chars().count(), 65);

		assert_eq!(
			ValidateMethod(&Multibyte),

			Err(TransferError::MethodLength(130))
		);

		// 65 ASCII bytes is under the limit, so length alone is what refused
		// the multibyte name above.
		assert!(ValidateMethod(&Method).is_ok());
	}

	#[test]
	fn MethodBoundariesAreOneAndOneTwentyEight() {
		assert!(ValidateMethod("m").is_ok());

		assert!(ValidateMethod(&"m".repeat(128)).is_ok());

		assert!(ValidateMethod("").is_err());

		assert!(ValidateMethod(&"m".repeat(129)).is_err());
	}

	#[test]
	fn WholeMessageCountsTheEnvelopeOverhead() {
		let Payload = vec![0u8; 64];

		let Frame = Notification("method", Payload.clone());

		// The payload alone fits...
		assert!(Payload.len() <= 64);

		// ...but the encoded envelope does not.
		assert_eq!(
			ValidateWholeMessage(&Frame, 64),

			Err(TransferError::WholeMessageTooLarge {
				Actual:Frame.encoded_len(),
				Max:64,
			})
		);

		// At its actual size it passes, so the check is a ceiling, not a ban.
		assert_eq!(
			ValidateWholeMessage(&Frame, Frame.encoded_len()),

			Ok(Frame.encoded_len())
		);
	}

	#[test]
	fn ValidateReturnsTheMeasuredSize() {
		let Frame = Notification("m", vec![1, 2, 3]);

		let (Kind, Actual) = Validate(&Frame, 1024).expect("fits");

		assert_eq!(Kind, PayloadKind::Notification);

		assert_eq!(Actual, Frame.encoded_len());
	}
}
