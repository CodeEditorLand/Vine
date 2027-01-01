//! # Client::State::Shared::Registry::NotificationBroadcast: the fan-out channel
//!
//! ## Contract
//!
//! - `Const`: the global notification broadcast channel.
//!
//! ## Limits
//!
//! - Capacity is `Limits::Broadcast::Const`; a slow subscriber loses the oldest
//!   frames.

lazy_static! {

	/// Global notification broadcast channel.
	///
	/// Every successful wire send publishes a `NotificationFrame` here
	/// so broadcast subscribers (Effect-TS fibers, OTel emitters, future
	/// Mist-WS bridge, dev log) observe the flow concurrently.
	pub static ref Const:tokio::sync::broadcast::Sender<NotificationFrame::ContractNotificationFrame> = {
		let (Sender, _) = tokio::sync::broadcast::channel(Broadcast::Const);

		Sender
	};
}

use lazy_static::lazy_static;

use crate::Client::Contract::NotificationFrame;

use super::super::Limits::Broadcast;
