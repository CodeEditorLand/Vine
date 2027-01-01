//! # Vine::Transfer::Envelope::PayloadKind: which arm an envelope carries
//!
//! ## Contract
//!
//! - `EnvelopePayloadKind`: the oneof arm: `Notification`, `Request`,
//!   `Response` or `Cancel`.
//!
//! ## Limits
//!
//! - A classification only; it does not validate the payload body.

/// Which arm an envelope carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnvelopePayloadKind {
	/// A notification payload.
	Notification,

	/// A request payload.
	Request,

	/// A response payload.
	Response,

	/// A cancel payload.
	Cancel,
}
