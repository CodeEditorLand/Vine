//! # Vine::Multiplexer::Core::Support::WaitForCancel: await the cancel signal
//!
//! ## Contract
//!
//! - `Fn(<Signal>)`: resolves once `Signal` is `true`.
//! - `MUST` park forever on a dropped sender instead of returning, so a closed
//!   cancel channel is not mistaken for a cancellation.
//!
//! ## Limits
//!
//! - Does not distinguish a closed channel from a pending one.

/// Resolve once `Signal` is `true`.
///
/// A dropped sender parks the future forever instead of returning, so a closed
/// cancel channel is not mistaken for a cancellation.
pub(in crate::Multiplexer) async fn Fn(Signal: &mut watch::Receiver<bool>) {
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
