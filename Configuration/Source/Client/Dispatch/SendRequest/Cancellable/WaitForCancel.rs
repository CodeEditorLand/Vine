//! # Client::Dispatch::SendRequest::Cancellable::WaitForCancel: await the cancel signal
//!
//! ## Contract
//!
//! - `Fn(Signal)`: resolves when `Signal` becomes `true`; a closed channel
//!   pends forever.
//!
//! ## Limits
//!
//! - A dropped sender parks the future instead of returning, so a closed cancel
//!   channel is not mistaken for a cancellation.

/// Resolve when `Signal` becomes `true`; a closed channel pends forever.
pub(super) async fn Fn(mut Signal:watch::Receiver<bool>) {

	loop {
		if *Signal.borrow_and_update() {
			return;
		}

		if Signal.changed().await.is_err() {
			std::future::pending::<()>().await;
		}
	}
}

use tokio::sync::watch;
