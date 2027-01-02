//! # Client::Dispatch::SendNotification: fire-and-forget notification
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Method>, <Parameters>)` returns `Result<(),
//!   VineError>`: sends a notification with no response and no per-call
//!   timeout; under `multiplexer` with `LAND_VINE_STREAMING=1` it tries the
//!   streaming multiplexer first and falls back to unary only for a delivery
//!   error that `IsSafeToFallback`; after a successful send it publishes the
//!   frame via `PublishNotification::Fn` and updates the connection metadata.
//! - `MUST NOT` send while `Client::Lifecycle::IsShuttingDown::Fn()` is true.
//! - Refuses a shutdown send with `VineError::Delivery(NotSent)`, a method name
//!   outside 1..=128 bytes with `VineError::RPCError`, an oversized payload
//!   with `VineError::MessageTooLarge`, an unknown sidecar with
//!   `VineError::ClientNotConnected`, and an ambiguous stream error with
//!   `VineError::Delivery` (`Result` + `match`).
//!
//! ## Limits
//!
//! - Does not wait for or report peer acknowledgement, and does not retry a
//!   stream error that may already have delivered the frame.

/// Fire-and-forget notification to a sidecar. No response, no per-call timeout.
/// Prefers the streaming multiplexer under `LAND_VINE_STREAMING=1` when the
/// `multiplexer` feature is on.
///
/// # Errors
///
/// Returns `VineError::Delivery(NotSent)` while shutting down,
/// `VineError::RPCError` for a method name outside 1..=128 bytes,
/// `VineError::MessageTooLarge` for an oversized payload,
/// `VineError::ClientNotConnected` when the sidecar is not pooled, and
/// `VineError::Delivery` for an ambiguous stream error.
pub async fn Fn(
	SideCarIdentifier: String,

	Method: String,

	Parameters: Value,
) -> Result<(), VineError> {
	if IsShuttingDown::Fn() {
		// Returning Ok here would claim a delivery that never happened.
		return Err(VineError::Delivery(Delivery::NotSent(
			"client is shutting down".into(),
		)));
	}

	if Method.is_empty() || Method.len() > 128 {
		return Err(VineError::RPCError(
			"Method name must be between 1 and 128 characters".to_string(),
		));
	}

	let Generation = ConnectionGeneration(&SideCarIdentifier);

	#[cfg(feature = "multiplexer")]
	{
		if crate::Client::Dispatch::StreamingEnabled::Fn() {
			match crate::Multiplexer::Core::Multiplexer::MultiplexerMultiplexer::Lookup(
				&SideCarIdentifier,
			) {
				Some(Mux) => {
					match Mux.IsClosed() {
						false => {
							let MethodForPublish = Method.clone();

							let ParametersForPublish = Parameters.clone();

							match Mux
								.Notify(Method.clone(), Parameters.clone())
								.await
							{
								Ok(()) => {
									UpdateSideCarActivity(
										&SideCarIdentifier,

										Generation,
									);

									PublishNotification::Fn(
										&SideCarIdentifier,

										&MethodForPublish,

										&ParametersForPublish,

		NotificationFrame::Direction::NotificationFrameDirectionEnum::Outbound,
									);

									return Ok(());
								},

								Err(Error) if Error.IsSafeToFallback() => {
									dev_log!(
										"grpc",

										"warn: [VineClient::SendNotification] \
										 streaming frame was not sent for \
										 '{}' ({}); trying unary",
										SideCarIdentifier,

										Error
									);
								},

								// Queued or ambiguous: a second send could
								// deliver the event twice.
								Err(Error) => {
									return Err(VineError::Delivery(Error));
								},
							}
						},

						true => {},
					}
				},

				None => {},
			}
		}
	}

	let ParameterBytes = to_vec(&Parameters)?;

	ValidateMessageSize(&ParameterBytes)?;

	let mut Client =
		SIDECAR_CLIENTS.read(&SideCarIdentifier, |_, Client| Client.clone());

	match Client {
		Some(ref mut Client) => {
			let MethodForPublish = Method.clone();

			let mut Request = tonic::Request::new(GenericNotification {
				method: Method,
				parameter: ParameterBytes,
			});

			crate::Security::Token::AttachToken::Fn(&mut Request)?;

			match Client.send_mountain_notification(Request).await {
				Ok(_) => {
					UpdateSideCarActivity(&SideCarIdentifier, Generation);

					dev_log!(
						"grpc",
						"[VineClient] Notification sent successfully to \
						 sidecar '{}'",
						SideCarIdentifier
					);

					PublishNotification::Fn(
						&SideCarIdentifier,

						&MethodForPublish,

						&Parameters,

						NotificationFrame::Direction::NotificationFrameDirectionEnum::Outbound,
					);

					Ok(())
				},

				Err(Status) => {
					if crate::Error::Classification::IsTransportFailure::Fn(
						&Status,
					) {
						RecordSideCarFailure(&SideCarIdentifier, Generation);
					}

					dev_log!(
						"grpc",
						"error: [VineClient] Failed to send notification to \
						 sidecar '{}': {}",
						SideCarIdentifier,
						Status
					);

					Err(VineError::from(Status))
				},
			}
		},

		None => Err(VineError::ClientNotConnected(SideCarIdentifier)),
	}
}

use serde_json::{Value, to_vec};

use crate::{
	Client::{
		Contract::NotificationFrame,
		Dispatch::PublishNotification,
		Lifecycle::IsShuttingDown,
		State::Shared::{
			Operations::{
				ConnectionGeneration::Fn as ConnectionGeneration,
				RecordSideCarFailure::Fn as RecordSideCarFailure,
				UpdateSideCarActivity::Fn as UpdateSideCarActivity,
				ValidateMessageSize::Fn as ValidateMessageSize,
			},
			Registry::SideCarClients::Const as SIDECAR_CLIENTS,
		},
	},
	Error::{
		Delivery::ErrorDelivery as Delivery,
		VineError::ErrorVineError as VineError,
	},
	Generated::GenericNotification,
	dev_log,
};
