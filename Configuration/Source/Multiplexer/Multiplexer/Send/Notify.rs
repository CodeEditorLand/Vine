//! # Vine::Multiplexer::Core::Multiplexer::Send::Notify: send a notification frame
//!
//! ## Contract
//!
//! - `Fn(&self, <Method>, <Parameters>) -> Result<(), Delivery>`: validates the
//!   method and whole-message size, then sends one notification frame
//!   (fire-and-forget).
//! - Success means the frame was accepted by the local queue; it is not proof
//!   that the peer received or applied the notification.
//!
//! ## Limits
//!
//! - A full queue waits up to `Multiplexer::State::Limits::NotifyBudget::Const`; a closed sink
//!   returns `NotSent`.

impl MultiplexerMultiplexer {
	/// Send a notification frame (fire-and-forget).
	///
	/// Success means the frame was accepted by the local queue. It is not proof
	/// that the peer received or applied the notification.
	pub async fn Notify(
		&self,

		Method: String,

		Parameters: Value,
	) -> Result<(), Delivery> {
		if self.Closed.load(Ordering::Acquire) {
			return Err(Delivery::StreamClosed(format!(
				"multiplexer for '{}' is closed",
				self.SideCarIdentifier
			)));
		}

		V!(Delivery_NotAdmitted(
			crate::Transfer::Envelope::ValidateMethod::Fn(&Method)
		))?;

		let Frame = Envelope {
			channel_id: 0,

			payload: Some(Payload::Notification(GenericNotification {
				method: Method,

				parameter: V!(Delivery_Serialization(serde_json::to_vec(
					&Parameters
				)))?,
			})),
		};

		V!(Delivery_NotAdmitted(
			crate::Transfer::Envelope::ValidateWholeMessage::Fn(
				&Frame,
				Limits::MaxFrameBytes::Const
			)
		))?;

		// Fast path: the channel usually has room, and `timeout` registers a
		// timer entry per notification even when the send completes
		// immediately. Only a full queue arms the budget.
		match self.Sink.try_send(Frame) {
			Ok(()) => Ok(()),

			Err(mpsc::error::TrySendError::Closed(_)) => {
				Err(Delivery::NotSent(
					"sink closed before the frame was sent".into(),
				))
			},

			Err(mpsc::error::TrySendError::Full(Frame)) => {
				match tokio::time::timeout(
					Limits::NotifyBudget::Const,
					self.Sink.send(Frame),
				)
				.await
				{
					Ok(Ok(())) => Ok(()),

					Ok(Err(_)) => {
						Err(Delivery::NotSent(
							"sink closed before the frame was sent".into(),
						))
					},

					Err(_) => {
						Err(Delivery::NotSent(
							"notification queue did not admit the frame in \
							 time"
								.into(),
						))
					},
				}
			},
		}
	}
}

use std::sync::atomic::Ordering;

use serde_json::Value;
use tokio::sync::mpsc;

use crate::{
	Error::Delivery::ErrorDelivery as Delivery,
	Generated::{Envelope, GenericNotification, envelope::Payload},
	Multiplexer::State::Limits,
};
use super::super::MultiplexerMultiplexer;
