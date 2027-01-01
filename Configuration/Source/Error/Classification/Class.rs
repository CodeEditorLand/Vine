//! # Vine::Error::Classification::Class: what a status is evidence about
//!
//! ## Contract
//!
//! - `ClassificationClass`: `Transport` (the transport is not carrying calls) or `Application`
//!   (the peer answered and refused the call).
//!
//! ## Limits
//!
//! - A classification only.

/// What a status is evidence about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassificationClass {

	/// The transport is not carrying calls (`Unavailable`).
	Transport,

	/// The peer answered and refused the call.
	Application,
}
