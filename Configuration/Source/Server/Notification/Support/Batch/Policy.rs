//! # Vine::Server::Notification::Actions::Support::Batch::Policy: batch limits
//!
//! ## Contract
//!
//! - `BatchPolicyRow`: the limits one coalescer applies - `MaxItems`,
//!   `MaxBytes` and `MaxDelay`.
//!
//! ## Limits
//!
//! - A row shape only; `Collect::Fn` applies the ceilings.

/// The limits one coalescer applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatchPolicyRow {
	/// The largest number of items in one batch.
	pub MaxItems: usize,

	/// The largest total item size in one batch.
	pub MaxBytes: usize,

	/// The longest time the first item may wait for the batch to stop.
	pub MaxDelay: Duration,
}

use std::time::Duration;
