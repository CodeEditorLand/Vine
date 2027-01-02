//! # Vine::Multiplexer::Multiplexer::Send::Request: send and await a response
//!
//! ## Contract
//!
//! - `Fn(&self, <Method>, <Parameters>, <Timeout>, <Cancel>) -> Result<Value,
//!   Delivery>`: sends a request and awaits the matching response; one absolute
//!   deadline covers queue admission, serialisation and the response wait.
//! - `MUST` remove the pending entry by its lease on every exit, including a
//!   dropped future.
//!
//! ## Limits
//!
//! - Does not retry; a frame that may have reached the peer is never replayed.

impl MultiplexerMultiplexer {
	/// Send a request and await the matching response.
	///
	/// One absolute deadline covers queue admission, serialisation and the
	/// response wait. The pending entry is removed by its lease on every exit,
	/// including a dropped future.
	pub async fn Request(
		&self,

		Method: String,

		Parameters: Value,

		Timeout: Duration,

		mut Cancel: watch::Receiver<bool>,
	) -> Result<Value, Delivery> {
		if self.Closed.load(Ordering::Acquire) {
			return Err(Delivery::StreamClosed(format!(
				"multiplexer for '{}' is closed",
				self.SideCarIdentifier
			)));
		}

		V!(Delivery_NotAdmitted(
			crate::Transfer::Envelope::ValidateMethod::Fn(&Method)
		))?;

		let Bytes =
			V!(Delivery_Serialization(serde_json::to_vec(&Parameters)))?;

		let Identifier = V!(Delivery_Required(
			self.AllocateIdentifier(),
			"request identifier space exhausted without a free slot"
		))?;

		let (Tx, Rx) = oneshot::channel();

		// Held for the whole call: dropping it removes the correlation entry.
		let _Lease =
			self.Pending.TryInsert(Identifier, Tx).ok_or_else(|| {
				Delivery::NotAdmitted(format!(
					"pending-request budget of {} is exhausted",
					Limits::MaxPending::Const
				))
			})?;

		let Frame = Envelope {
			channel_id: 0,

			payload: Some(Payload::Request(GenericRequest {
				method: Method.clone(),

				parameter: Bytes,

				request_identifier: Identifier,
			})),
		};

		V!(Delivery_NotAdmitted(
			crate::Transfer::Envelope::ValidateWholeMessage::Fn(
				&Frame,
				Limits::MaxFrameBytes::Const
			)
		))?;

		if *Cancel.borrow() {
			return Err(Delivery::CanceledBeforeSend);
		}

		// One pinned timer for both the admission wait and the response wait:
		// `timeout_at` plus a separate timer registered two timers for the same
		// deadline.
		let DeadlineTimer = tokio::time::sleep(Timeout);

		tokio::pin!(DeadlineTimer);

		// Queue admission is part of the deadline, not outside it.
		tokio::select! {
			biased;

			_ = WaitForCancel::Fn(&mut Cancel) => {
				return Err(Delivery::CanceledBeforeSend);
			},

			Admitted = self.Sink.send(Frame) => {
				match Admitted {
					Ok(()) => {},

					Err(_) => {
						return Err(Delivery::NotSent(
							"sink closed before the frame was sent".into(),
						));
					},
				}
			},

			_ = &mut DeadlineTimer => {
				return Err(Delivery::NotSent(
					"deadline elapsed while waiting for queue capacity".into(),
				));
			},
		}

		// The frame may have reached the peer from here on: every outcome is
		// either a terminal result or ambiguous.
		let Outcome = tokio::select! {
			biased;

			_ = WaitForCancel::Fn(&mut Cancel) => Outcome::MultiplexerOutcomeEnum::Canceled,

			Response = Rx => Outcome::MultiplexerOutcomeEnum::Response(Response),

			_ = &mut DeadlineTimer => Outcome::MultiplexerOutcomeEnum::TimedOut,
		};

		match Outcome {
			Outcome::MultiplexerOutcomeEnum::Response(Ok(Response)) => {
				if Response.request_identifier != Identifier {
					return Err(Delivery::ProtocolViolation(format!(
						"response id {} does not match pending id {}",
						Response.request_identifier, Identifier
					)));
				}

				DecodeResponse::Fn(Response)
			},

			Outcome::MultiplexerOutcomeEnum::Response(Err(_)) => {
				Err(Delivery::StreamClosed(
					"response sender dropped before a response arrived".into(),
				))
			},

			Outcome::MultiplexerOutcomeEnum::TimedOut => {
				self.SendCancel(Identifier).await;

				Err(Delivery::Timeout {
					Milliseconds: Timeout.as_millis() as u64,
				})
			},

			Outcome::MultiplexerOutcomeEnum::Canceled => {
				self.SendCancel(Identifier).await;

				Err(Delivery::CanceledAfterSend)
			},
		}
	}
}

use std::{sync::atomic::Ordering, time::Duration};

use serde_json::Value;
use tokio::sync::{oneshot, watch};

use crate::{
	Error::Delivery::ErrorDelivery as Delivery,
	Generated::{Envelope, GenericRequest, envelope::Payload},
	Multiplexer::{
		State as Limits,
		State as Outcome,
		Core as Support::{DecodeResponse, WaitForCancel},
	},
};
use super::super::MultiplexerMultiplexer;
