//! # Client::Connection::WaitForClientConnection::Interval: slice upper bound
//!
//! ## Contract
//!
//! - `Const: u64 = 100`: upper bound on a single `notified()` slice before
//!   re-checking the connected flag, in milliseconds.
//!
//! ## Limits
//!
//! - Wakeups from `Client::State::Shared::Notify::Fire::Fn` still land immediately; the slice
//!   only bounds the lost-wakeup worst case.

/// Upper bound on a single `notified()` slice before re-checking the
/// connected flag. Wakeups from `Client::State::Shared::Notify::Fire::Fn` still land
/// immediately; the slice only bounds the lost-wakeup worst case.
pub(super) const Const: u64 = 100;
