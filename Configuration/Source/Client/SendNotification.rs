//! # Client::SendNotification: fire-and-forget notification
//!
//! ## What this is
//!
//! Sends a notification with no response and no per-call timeout; prefers the
//! streaming multiplexer under `LAND_VINE_STREAMING=1` with the `multiplexer`
//! feature and falls through to unary on failure. After a successful wire
//! send it fans out via `PublishNotification` so broadcast subscribers see
//! the same flow.
//!
//! ## What it refuses
//!
//! - A send after `MarkShutdown` or an oversized message: returns a typed
//!   delivery error rather than a silent success.

use serde_json::{Value, to_vec};

use crate::{
	Client::{
		IsShuttingDown,
		NotificationFrame,
		PublishNotification,
		Shared::{
			ConnectionGeneration,
			RecordSideCarFailure,
			SIDECAR_CLIENTS,
			UpdateSideCarActivity,
			ValidateMessageSize,
		},
	},
	Error::{Delivery, VineError},
	Generated::GenericNotification,
	dev_log,
};

/// Fire-and-forget notification to a sidecar. No response, no per-call timeout.
/// Prefers the streaming multiplexer under `LA
pub async fn Fn(
	SideCarIdentifier:String,

	Method:String,

	Parameters:Value,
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
		if std::env::var("LAND_VINE_STREAMING").as_deref() == Ok("1") {
			match crate::Multiplexer::Multiplexer::Lookup(&SideCarIdentifier) {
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

										NotificationFrame::Direction::Outbound,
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

			let Request =
				GenericNotification { method:Method, parameter:ParameterBytes };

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

						NotificationFrame::Direction::Outbound,
					);

					Ok(())
				},

				Err(Status) => {
					if crate::Error::Classification::IsTransportFailure(&Status)

					{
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
