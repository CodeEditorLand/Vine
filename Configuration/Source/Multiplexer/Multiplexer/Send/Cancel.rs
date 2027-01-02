//! # Vine::Multiplexer::Core::Multiplexer::Send::Cancel: send a cancel frame
//!
//! ## Contract
//!
//! - `Fn(&self, <RequestIdentifier>) -> Result<(), Delivery>`: sends a Cancel
//!   frame asking the peer to abort an in-flight request matching
//!   `RequestIdentifier`, and drops the local pending entry.
//!
//! ## Limits
//!
//! - Delivery of the cancel is not proof that the remote work stopped.

impl MultiplexerMultiplexer {
	/// Send a Cancel frame asking the peer to abort an in-flight
	/// request matching `RequestIdentifier`, and drop the local pending entry.
	///
	/// Delivery of the cancel is not proof that the remote work stopped.
	pub async fn Cancel(&self, RequestIdentifier: u64) -> Result<(), Delivery> {
		self.Pending.Remove(RequestIdentifier);

		if self.Closed.load(Ordering::Acquire) {
			return Err(Delivery::StreamClosed(
				"multiplexer is already closed".into(),
			));
		}

		match tokio::time::timeout(
			Limits::CancelBudget::Const,
			self.Sink.send(Envelope {
				channel_id: 0,

				payload: Some(Payload::Cancel(CancelOperationRequest {
					request_identifier_to_cancel: RequestIdentifier,
				})),
			}),
		)
		.await
		{
			Ok(Ok(())) => Ok(()),

			Ok(Err(_)) => {
				Err(Delivery::NotSent("cancel frame was not admitted".into()))
			},

			Err(_) => {
				Err(Delivery::NotSent(
					"cancel frame exceeded its budget".into(),
				))
			},
		}
	}
}

use std::sync::atomic::Ordering;

use crate::{
	Error::Delivery::ErrorDelivery as Delivery,
	Generated::{CancelOperationRequest, Envelope, envelope::Payload},
	Multiplexer::State::Limits,
};
use super::super::MultiplexerMultiplexer;
