//! # Vine::Error::VineError::IsRecoverable: retry predicate
//!
//! ## Contract
//!
//! - `Fn(&self) -> bool`: `true` for `RequestTimeout`, `ConnectionFailed`,
//!   `ConnectionLost` and `TonicTransportError`; `false` otherwise.
//!
//! ## Limits
//!
//! - A classification only; the caller decides whether to retry.

impl ErrorVineError {

	/// Returns `true` when the error category is recoverable via a retry.
	///
	/// Recoverable variants include timeouts, connection failures,
	/// connection loss, and tonic transport errors. All other variants
	/// return `false`, indicating the caller should fall back or
	/// surface the error rather than retrying.
	///
	/// ## Returns
	///
	/// `true` for [`RequestTimeout`](Enum::RequestTimeout),
	/// [`ConnectionFailed`](Enum::ConnectionFailed),
	/// [`ConnectionLost`](Enum::ConnectionLost), and
	/// [`TonicTransportError`](Enum::TonicTransportError).
	pub fn IsRecoverable(&self) -> bool {
		matches!(
			self,

			Self::RequestTimeout { .. }
				| Self::ConnectionFailed { .. }
				| Self::ConnectionLost(_)
				| Self::TonicTransportError(_)
		)
	}
}

use super::ErrorVineError;
