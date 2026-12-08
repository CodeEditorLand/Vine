//! # Client::WaitForClientConnection: await the handshake without polling
//!
//! ## What this is
//!
//! Waits for Cocoon's gRPC connection by awaiting the shared notifier
//! `Shared::GetConnectionNotify` returns, in short slices, re-checking
//! `IsClientConnected` between them.
//!
//! ## Why it exists
//!
//! `notify_waiters` only wakes waiters already registered, so a waiter that
//! subscribes after the handshake fired would block for the whole budget even
//! though the client is already in the pool. The re-check between slices closes
//! that lost-wakeup window, and `BudgetMilliseconds` stays the hard cap for the
//! pathological "Cocoon never starts" case.
//!
//! ## What it refuses
//!
//! - A poll loop: every wait is a `notified()` slice, so an idle wait costs
//!   nothing.
//! - A wait past shutdown: the flag is checked before the first await and after
//!   every wake.
//!
//! Implementation detail: `Const` is the slice bound, read by `Fn` alone.

use std::time::Duration;

use crate::Client::{
	IsClientConnected,
	IsShuttingDown,
	Shared::GetConnectionNotify,
};

/// Upper bound on a single `notified()` slice before re-checking the
/// connected flag. Wakeups via `FireConnectionNotify` still land
/// immediately; the slice only bounds the lost-wakeup worst case.
const Const:u64 = 100;

/// Await Cocoon's gRPC connection without polling. `GetConnectionNotify`
/// returns a shared `tokio::sync::Notify` that `Conne
pub async fn Fn(SideCarIdentifier:&str, BudgetMilliseconds:u64) -> bool {
	if IsShuttingDown::Fn() {
		return false;
	}

	if IsClientConnected::Fn(SideCarIdentifier) {
		return true;
	}

	let Notifier = Shared::Notify::Get::Fn(SideCarIdentifier);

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
