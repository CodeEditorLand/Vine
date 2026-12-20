//! # Vine::Transfer::Envelope: presence, method length and whole-message size
//!
//! ## Contract
//!
//! - `KindOf(<Frame>) -> Result<PayloadKind, TransferError>`: classifies the
//!   oneof arm (`Notification`, `Request`, `Response`, `Cancel`) and refuses an
//!   unset payload.
//! - `ValidateMethod(<Method>) -> Result<(), TransferError>`: requires a method
//!   name of 1..=128 bytes (`MaxMethodBytes`), measured with `str::len`.
//! - `ValidateWholeMessage(<Frame>, <Max>) -> Result<usize, TransferError>`:
//!   measures `encoded_len()` of the whole envelope and returns it when `<=
//!   Max`, otherwise refuses with the actual and max sizes.
//! - `Validate(<Frame>, <Max>) -> Result<(PayloadKind, usize), TransferError>`:
//!   runs `KindOf` then `ValidateWholeMessage` and returns the kind and
//!   measured size.
//! - Refuses an unset payload: returns `TransferError::UnsetPayload`
//!   (mechanism: `match` on `payload`).
//! - Refuses a method name of length 0 or above 128 bytes: returns
//!   `TransferError::MethodLength` (mechanism: `if Length == 0 || Length >
//!   MaxMethodBytes`).
//! - Refuses an envelope whose encoded size exceeds `Max`: returns
//!   `TransferError::WholeMessageTooLarge { Actual, Max }` (mechanism: `if
//!   Actual > Max`).
//!
//! ## Limits
//!
//! - Does not validate the payload body or method contents; only presence, byte
//!   length, and encoded size.
//! - `Validate` does not call `ValidateMethod`; method length is checked only
//!   by `ValidateMethod`.
//! - `MaxMethodBytes` is a constant; callers cannot override it through these
//!   functions.
//! - Method length is measured in bytes (`len()`), not characters.
//!
//! Because: the unary path measured only JSON parameter bytes, while the
//! streaming path serialised the whole envelope, so a payload at the limit
//! could still produce an over-limit frame once method, identifiers, and the
//! oneof tag were added.

use prost::Message;

use super::TransferError;

use crate::Generated::{Envelope, envelope::Payload};

/// The longest method name accepted on the wire, in bytes.
pub const MaxMethodBytes:usize = 128;

/// Which arm an envelope carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PayloadKind {

	/// A notification payload.
	Notification,

	/// A request payload.
	Request,

	/// A response payload.
	Response,

	/// A cancel payload.
	Cancel,
}

/// Classify the envelope's payload, refusing an unset one.
///
/// # Errors
///
/// Returns `TransferError::UnsetPayload` when `payload` is `None`.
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
///
/// # Errors
///
/// Returns `TransferError::MethodLength` when the length is `0` or above
/// `MaxMethodBytes`.
pub fn ValidateMethod(Method:&str) -> Result<(), TransferError> {

	let Length = Method.len();

	if Length == 0 || Length > MaxMethodBytes {
		Err(TransferError::MethodLength(Length))
	} else {
		Ok(())
	}
}

/// Measure the encoded envelope and refuse one above `Max`.
///
/// # Errors
///
/// Returns `TransferError::WholeMessageTooLarge` when `encoded_len()` exceeds
/// `Max`.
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
///
/// # Errors
///
/// Returns the error from `KindOf` or `ValidateWholeMessage`.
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
			channel_id:0,

			payload:Some(Payload::Notification(GenericNotification {
				method:Method.to_string(),

				parameter:Parameter,
			})),
		}
	}

	/// An envelope with no payload is refused by both `KindOf` and `Validate`.
	#[test]
	fn UnsetPayloadIsRefused() {
		let Frame = Envelope { channel_id:0, payload:None };

		assert_eq!(KindOf(&Frame), Err(TransferError::UnsetPayload));

		assert_eq!(Validate(&Frame, 1024), Err(TransferError::UnsetPayload));
	}

	/// Each oneof arm maps to its matching `PayloadKind`.
	#[test]
	fn EveryArmIsRecognised() {
		let NotificationFrame = Notification("m", Vec::new());

		assert_eq!(KindOf(&NotificationFrame), Ok(PayloadKind::Notification));

		let RequestFrame = Envelope {
			channel_id:0,

			payload:Some(Payload::Request(GenericRequest {
				method:"m".into(),

				parameter:Vec::new(),

				request_identifier:1,
			})),
		};

		assert_eq!(KindOf(&RequestFrame), Ok(PayloadKind::Request));

		let ResponseFrame = Envelope {
			channel_id:0,

			payload:Some(Payload::Response(GenericResponse {
				error:None,

				request_identifier:1,

				result:Vec::new(),
			})),
		};

		assert_eq!(KindOf(&ResponseFrame), Ok(PayloadKind::Response));

		let CancelFrame = Envelope {
			channel_id:0,

			payload:Some(Payload::Cancel(CancelOperationRequest {
				request_identifier_to_cancel:1,
			})),
		};

		assert_eq!(KindOf(&CancelFrame), Ok(PayloadKind::Cancel));
	}

	/// Method length is measured in bytes, not characters.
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

	/// Method lengths 1 and 128 are accepted; 0 and 129 are refused.
	#[test]
	fn MethodBoundariesAreOneAndOneTwentyEight() {
		assert!(ValidateMethod("m").is_ok());

		assert!(ValidateMethod(&"m".repeat(128)).is_ok());

		assert!(ValidateMethod("").is_err());

		assert!(ValidateMethod(&"m".repeat(129)).is_err());
	}

	/// The whole encoded envelope, not just the payload, is measured against
	/// the ceiling.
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

	/// `Validate` returns the payload kind and the measured encoded size.
	#[test]
	fn ValidateReturnsTheMeasuredSize() {
		let Frame = Notification("m", vec![1, 2, 3]);

		let (Kind, Actual) = Validate(&Frame, 1024).expect("fits");

		assert_eq!(Kind, PayloadKind::Notification);

		assert_eq!(Actual, Frame.encoded_len());
	}
}
