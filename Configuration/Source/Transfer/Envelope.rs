//! # Vine::Transfer::Envelope: presence, method length and whole-message size
//!
//! ## Contract
//!
//! - `KindOf::Fn(<Frame>) -> Result<PayloadKind::EnvelopePayloadKind,
//!   TransferError::TransferTransferError>`: classifies the oneof arm
//!   (`Notification`, `Request`, `Response`, `Cancel`) and refuses an unset
//!   payload.
//! - `ValidateMethod::Fn(<Method>) -> Result<(),
//!   TransferError::TransferTransferError>`: requires a method name of 1..=128
//!   bytes (`MaxMethodBytes::Const`), measured with `str::len`.
//! - `ValidateWholeMessage::Fn(<Frame>, <Max>) -> Result<usize,
//!   TransferError::TransferTransferError>`: measures `encoded_len()` of the
//!   whole envelope and returns it when `<= Max`, otherwise refuses with the
//!   actual and max sizes.
//! - `Validate::Fn(<Frame>, <Max>) -> Result<(PayloadKind::EnvelopePayloadKind,
//!   usize), TransferError::TransferTransferError>`: runs `KindOf::Fn` then
//!   `ValidateWholeMessage::Fn` and returns the kind and measured size.
//! - Refuses an unset payload: returns
//!   `TransferError::TransferTransferError::UnsetPayload` (mechanism: `match`
//!   on `payload`).
//! - Refuses a method name of length 0 or above 128 bytes: returns
//!   `TransferError::TransferTransferError::MethodLength` (mechanism: `if
//!   Length == 0 || Length
//!   > MaxMethodBytes::Const`).
//! - Refuses an envelope whose encoded size exceeds `Max`: returns
//!   `TransferError::TransferTransferError::WholeMessageTooLarge { Actual, Max
//!   }` (mechanism: `if Actual > Max`).
//!
//! ## Limits
//!
//! - Does not validate the payload body or method contents; only presence, byte
//!   length, and encoded size.
//! - `Validate::Fn` does not call `ValidateMethod::Fn`; method length is
//!   checked only by `ValidateMethod::Fn`.
//! - `MaxMethodBytes::Const` is a constant; callers cannot override it through
//!   these functions.
//! - Method length is measured in bytes (`len()`), not characters.
//!
//! Because: the unary path measured only JSON parameter bytes, while the
//! streaming path serialised the whole envelope, so a payload at the limit
//! could still produce an over-limit frame once method, identifiers, and the
//! oneof tag were added.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod KindOf;

pub mod MaxMethodBytes;

pub mod PayloadKind;

pub mod Validate;

pub mod ValidateMethod;

pub mod ValidateWholeMessage;

#[cfg(test)]
mod Test;
