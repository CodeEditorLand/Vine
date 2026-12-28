//! # Client::Dispatch::SendRequest::NeverCancelled: the inert cancel signal
//!
//! ## Contract
//!
//! - `Fn() -> watch::Receiver<bool>`: returns a shared, always-`false` cancel
//!   signal whose sender is held alive for the process lifetime, so `Fn`
//!   callers never observe a spurious cancellation.
//!
//! ## Limits
//!
//! - A process-wide singleton; the sender is never dropped.

/// A shared, always-`false` cancel signal whose sender is held alive for the
/// process lifetime, so `Fn` callers never observe a spurious cancellation.
pub(super) fn Fn() -> watch::Receiver<bool> {

	static Signal:OnceLock<(watch::Sender<bool>, watch::Receiver<bool>)> =
		OnceLock::new();

	Signal.get_or_init(|| watch::channel(false)).1.clone()
}

use std::sync::OnceLock;

use tokio::sync::watch;
