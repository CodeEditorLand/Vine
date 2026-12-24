//! # Vine::Transfer::Envelope::Validate: complete preflight
//!
//! ## Contract
//!
//! - `Fn(<Frame>, <Max>) -> Result<(PayloadKind::Enum, usize),
//!   TransferError::Enum>`: runs `KindOf::Fn` then
//!   `ValidateWholeMessage::Fn` and returns the kind and measured size.
//!
//! ## Limits
//!
//! - Does not call `ValidateMethod::Fn`; method length is checked separately.

/// The complete preflight: a set payload and a bounded encoded size.
///
/// # Errors
///
/// Returns the error from `KindOf::Fn` or `ValidateWholeMessage::Fn`.
pub fn Fn(
	Frame:&Envelope,

	Max:usize,
) -> Result<(PayloadKind::Enum, usize), TransferError::Enum> {
	let PayloadKind = KindOf::Fn(Frame)?;

	Ok((PayloadKind, ValidateWholeMessage::Fn(Frame, Max)?))
}

use super::KindOf;

use super::PayloadKind;

use super::ValidateWholeMessage;

use super::super::TransferError;

use crate::Generated::Envelope;
