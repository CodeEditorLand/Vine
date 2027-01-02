//! # Vine::Server::Notification::Actions::Support::Batch::Reason: why a batch stopped
//!
//! ## Contract
//!
//! - `BatchReason`: `Deadline`, `Items`, `Bytes` or `Closed`.
//!
//! ## Limits
//!
//! - A classification only.

/// Why a batch stopped collecting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchReason {
	/// The delay window elapsed.
	Deadline,

	/// The item budget was reached.
	Items,

	/// The byte budget was reached.
	Bytes,

	/// The channel closed.
	Closed,
}
