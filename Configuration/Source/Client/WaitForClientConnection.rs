//! # Client::WaitForClientConnection: await the handshake without polling
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <BudgetMilliseconds>) -> bool`: returns `true`
//!   once `IsClientConnected` reports the sidecar connected, and `false` when
//!   `IsShuttingDown` is set or the budget expires.
//! - `MUST` re-check `IsClientConnected` between `notified()` slices so a
//!   handshake that fired before the waiter registered is not missed.
//! - `MUST NOT` wait past shutdown: the flag is checked before the first await
//!   and after every wake.
//! - `MUST NOT` poll: every wait is a `notified()` slice bounded by `Const`.
//!
//! ## Limits
//!
//! - Does not extend the budget: `BudgetMilliseconds` is the hard cap for the
//!   case where Cocoon never starts.
//!
//! Because: `notify_waiters` wakes only waiters already registered, so a waiter
//! that subscribes after the handshake fired would block for the whole budget
//! even though the client is already in the pool; the re-check between slices
//! closes that lost-wakeup window.

use std::time::Duration;

use crate::Client::{IsClientConnected, IsShuttingDown, Shared};

/// Upper bound on a single `notified()` slice before re-checking the
/// connected flag. Wakeups from `Shared::Notify::Fire::Fn` still land
/// immediately; the slice only bounds the lost-wakeup worst case.
const Const:u64 = 100;

/// Await Cocoon's gRPC connection without polling.
///
/// `Shared::Notify::Get::Fn` returns a shared `tokio::sync::Notify` that
/// `ConnectToSideCar` fires through `Shared::Notify::Fire::Fn` after inserting
/// the client. Returns `true` once the sidecar is connected, `false` on
/// shutdown or budget expiry.
pub async fn Fn(SideCarIdentifier:&str, BudgetMilliseconds:u64) -> bool {

	if IsShuttingDown::Fn() {
		return false;
	}

	if IsClientConnected::Fn(SideCarIdentifier) {
		return true;
	}

	let Notifier = crate::Client::Shared::Notify::Get::Fn(SideCarIdentifier);

	let Deadline =
		tokio::time::Instant::now() + Duration::from_millis(BudgetMilliseconds);

	loop {
		if IsClientConnected::Fn(SideCarIdentifier) {
			return true;
		}

		if IsShuttingDown::Fn() {
			return false;
		}

		let Remaining =
			Deadline.saturating_duration_since(tokio::time::Instant::now());

		if Remaining.is_zero() {
			// Budget expired - do a final check in case the connection
			// landed in the window since the last re-check.
			return IsClientConnected::Fn(SideCarIdentifier);
		}

		let Slice = Remaining.min(Duration::from_millis(Const));

		let _ = tokio::time::timeout(Slice, Notifier.notified()).await;
	}
}
