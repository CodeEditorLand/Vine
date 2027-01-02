//! # Client::Connection::WaitForClientConnection: await the handshake without polling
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
//! - `MUST NOT` poll: every wait is a `notified()` slice bounded by
//!   `Interval::Const`.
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

pub mod Interval;

/// Await Cocoon's gRPC connection without polling.
///
/// `Client::State::Shared::Notify::Get::Fn` returns a shared
/// `tokio::sync::Notify` that `Client::Connection::ConnectToSideCar` fires
/// through `Client::State::Shared::Notify::Fire::Fn` after inserting the
/// client. Returns `true` once the sidecar is connected, `false` on shutdown or
/// budget expiry.
pub async fn Fn(SideCarIdentifier: &str, BudgetMilliseconds: u64) -> bool {
	if IsShuttingDown::Fn() {
		return false;
	}

	if IsClientConnected::Fn(SideCarIdentifier) {
		return true;
	}

	let Notifier =
		crate::Client::State::Shared::Notify::Get::Fn(SideCarIdentifier);

	let Clock = Hosted::Time::System_Clock::System_Clock::New();

	let Deadline = Clock.Uptime() + Duration::from_millis(BudgetMilliseconds);

	loop {
		if IsClientConnected::Fn(SideCarIdentifier) {
			return true;
		}

		if IsShuttingDown::Fn() {
			return false;
		}

		let Remaining = Deadline.saturating_sub(Clock.Uptime());

		if Remaining.is_zero() {
			// Budget expired - do a final check in case the connection
			// landed in the window since the last re-check.
			return IsClientConnected::Fn(SideCarIdentifier);
		}

		let _ = tokio::time::timeout(
			Remaining.min(Duration::from_millis(Interval::Const)),
			Notifier.notified(),
		)
		.await;
	}
}

use std::time::Duration;

use crate::Client::{
	Connection::IsClientConnected,
	Lifecycle::IsShuttingDown,
	State::Shared,
};
