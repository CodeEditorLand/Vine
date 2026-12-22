//! # Client::SendRequest: send a request and await the reply
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Method>, <Parameters>, <TimeoutMilliseconds>)`
//!   returns `Result<Value, VineError>`: delegates to `Cancellable::Fn` with a
//!   never-fired watch receiver; `0` milliseconds selects
//!   `Client::Shared::Default::Const`.
//! - `Cancellable::Fn` validates the method name and message size, prefers the
//!   streaming multiplexer under `multiplexer` with `LAND_VINE_STREAMING=1`,
//!   falls back to unary only for `Delivery::NotAdmitted` / `NotSent`, bounds
//!   the call with a per-call deadline, and updates per-connection metadata.
//! - `MUST` match the response `request_identifier` to the request and read the
//!   error arm before the result bytes.
//! - Refuses a send after `MarkShutdown` with `VineError::ClientNotConnected`,
//!   a method name outside 1..=128 bytes, an oversized payload with
//!   `VineError::MessageTooLarge`, a timeout with `VineError::RequestTimeout`,
//!   a cancellation with `VineError::RequestCanceled`, a mismatched id or
//!   non-JSON result with `Delivery::ProtocolViolation`, and a remote error
//!   with `Delivery::RemoteRefused` (`Result` + `match`).
//!
//! ## Limits
//!
//! - Does not retry a stream error that may have executed, and `Fn` cannot be
//!   cancelled once started.
//!
//! Implementation detail: `NeverCancelled` is read by `Fn` alone - it hands
//! back a receiver whose sender is never dropped, so the plain call cannot be
//! cancelled - and so it lives here rather than at its own address.

use std::{sync::OnceLock, time::Duration};

use serde_json::{Value, from_slice, to_vec};

use tokio::{sync::watch, time::timeout};

use crate::{
	Client::{
		IsShuttingDown,
		Shared::{
			RecordSideCarFailure,
			SIDECAR_CLIENTS,
			UpdateSideCarActivity,
			ValidateMessageSize,
		},
	},
	Error::VineError,
	Generated::{CancelOperationRequest, GenericRequest},
	dev_log,
};

pub mod Cancellable {
	//! # Client::SendRequest::Cancellable: an RPC that can be cancelled
	//!
	//! ## Contract
	//!
	//! - `Fn(<SideCarIdentifier>, <Method>, <Parameters>,
	//!   <TimeoutMilliseconds>, <CancelSignal>)` returns `Result<Value,
	//!   VineError>`: races the call against `CancelSignal`, and on cancel
	//!   sends `CancelOperation` for the request identifier in a spawned task.
	//! - `MUST` return `Value::Null` for an empty result with no error arm.
	//! - Refuses a pre-cancelled signal and a cancel during the call with
	//!   `VineError::RequestCanceled` (`Result` + `match`).
	//!
	//! ## Limits
	//!
	//! - Does not guarantee the peer receives `CancelOperation` before it
	//!   completes the call.
	//!
	//! Implementation detail: `WaitForCancel` is read by `Fn` alone, so it
	//! lives here rather than at its own address.

	use std::{sync::OnceLock, time::Duration};

	use serde_json::{Value, from_slice, to_vec};

	use tokio::{sync::watch, time::timeout};

	use crate::{
		Client::{
			IsShuttingDown,
			Shared::{
				ConnectionGeneration,
				RecordSideCarFailure,
				SIDECAR_CLIENTS,
				UpdateSideCarActivity,
				ValidateMessageSize,
			},
		},
		Error::{Delivery, VineError},
		Generated::{CancelOperationRequest, GenericRequest},
		dev_log,
	};

	/// Send one request and await its reply, racing `CancelSignal`.
	///
	/// # Errors
	///
	/// Returns `VineError::ClientNotConnected` while shutting down or when the
	/// sidecar is not pooled, `VineError::RPCError` for a bad method name or
	/// transport failure, `VineError::MessageTooLarge` for an oversized
	/// payload, `VineError::RequestCanceled` for a cancel, and
	/// `VineError::RequestTimeout` for an expired deadline.
	pub async fn Fn(
		SideCarIdentifier:&str,

		Method:String,

		Parameters:Value,

		TimeoutMilliseconds:u64,

		CancelSignal:watch::Receiver<bool>,
	) -> Result<Value, VineError> {
		if IsShuttingDown::Fn() {
			return Err(VineError::ClientNotConnected(
				SideCarIdentifier.to_string(),
			));
		}

		if Method.is_empty() || Method.len() > 128 {
			return Err(VineError::RPCError(
				"Method name must be between 1 and 128 characters".to_string(),
			));
		}

		if *CancelSignal.borrow() {
			return Err(VineError::RequestCanceled {
				MethodName:Method,
				SideCarIdentifier:SideCarIdentifier.to_string(),
			});
		}

		let TimeoutDuration =
			Duration::from_millis(if TimeoutMilliseconds > 0 {
				TimeoutMilliseconds
			} else {
				crate::Client::Shared::Default::Const
			});

		// The generation that owns the connection now. A completion is applied
		// only if it still belongs to this generation.
		let Generation = ConnectionGeneration(SideCarIdentifier);

		#[cfg(feature = "multiplexer")]
		{
			if std::env::var("LAND_VINE_STREAMING").as_deref() == Ok("1") {
				match crate::Multiplexer::Multiplexer::Lookup(SideCarIdentifier)

				{
					Some(Mux) => {
						match Mux.IsClosed() {
							false => {
								match Mux
									.Request(
										Method.clone(),

										Parameters.clone(),

										TimeoutDuration,

										CancelSignal.clone(),
									)
									.await
								{
									Ok(Result_) => {
										UpdateSideCarActivity(
											SideCarIdentifier,

											Generation,
										);

										return Ok(Result_);
									},

									// Nothing reached the peer: a unary attempt
									// is the same request, not a replay.
									Err(Delivery::NotAdmitted(Reason))

									| Err(Delivery::NotSent(Reason)) => {
										dev_log!(
											"grpc",

											"warn: [VineClient::SendRequest] \
											 streaming attempt was not sent \
											 for '{}::{}' ({}); trying unary",
											SideCarIdentifier,

											Method,

											Reason
										);
									},

									Err(Delivery::Timeout { Milliseconds }) => {
										return Err(
											VineError::RequestTimeout {
												MethodName:Method,
												SideCarIdentifier:
													SideCarIdentifier
														.to_string(),
												TimeoutMilliseconds:
													Milliseconds,
											},
										);
									},

									Err(Delivery::CanceledBeforeSend)

									| Err(Delivery::CanceledAfterSend) => {
										return Err(
											VineError::RequestCanceled {
												MethodName:Method,
												SideCarIdentifier:
													SideCarIdentifier
														.to_string(),
											},
										);
									},

									// A remote error, a protocol violation or a
									// closed stream may have executed: never
									// replay.
									Err(Other) => {
										return Err(VineError::Delivery(Other));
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

		let ParameterBytes = to_vec(&Parameters).map_err(|E| {
			VineError::RPCError(format!(
				"Failed to serialize parameters: {}",

				E
			))
		})?;

		ValidateMessageSize(&ParameterBytes)?;

		let Client =
			SIDECAR_CLIENTS.read(SideCarIdentifier, |_, Client| Client.clone());

		let Some(mut Client) = Client else {
			return Err(VineError::ClientNotConnected(
				SideCarIdentifier.to_string(),
			));
		};

		use std::sync::atomic::{AtomicU64, Ordering as AO};

		static Sequence:AtomicU64 = AtomicU64::new(1);

		let RequestIdentifier = Sequence.fetch_add(1, AO::Relaxed);

		let MethodForLog = Method.clone();

		let mut Request = tonic::Request::new(GenericRequest {
			method:Method,

			parameter:ParameterBytes,

			request_identifier:RequestIdentifier,
		});

		crate::Security::AttachToken(&mut Request)?;

		let mut CancelClient = Client.clone();

		let Result_ = tokio::select! {
			Outcome = timeout(TimeoutDuration, Client.process_mountain_request(Request)) => Outcome,

			_ = WaitForCancel(CancelSignal) => {
				tokio::spawn(async move {
					let mut CancelRequest = tonic::Request::new(
						CancelOperationRequest { request_identifier_to_cancel:RequestIdentifier },
					);

					if crate::Security::AttachToken(&mut CancelRequest).is_err() {
						return;
					}

					match CancelClient
						.cancel_operation(CancelRequest)
						.await
					{
						Ok(_) => {
							dev_log!(
								"grpc",

								"[VineClient::SendRequest] CancelOperation delivered for request {}",

								RequestIdentifier
							);
						},

						Err(Status) => {
							dev_log!(
								"grpc",

								"warn: [VineClient::SendRequest] CancelOperation for request {} failed: {}",

								RequestIdentifier,

								Status
							);
						},
					}
				});

				dev_log!(
					"grpc",

					"[VineClient::SendRequest] request {} ('{}::{}') cancelled by caller",

					RequestIdentifier,

					SideCarIdentifier,

					MethodForLog
				);

				return Err(VineError::RequestCanceled {
					SideCarIdentifier:SideCarIdentifier.to_string(),
					MethodName:MethodForLog,
				});
			},
		};

		match Result_ {
			Ok(Ok(Response)) => {
				UpdateSideCarActivity(SideCarIdentifier, Generation);

				dev_log!(
					"grpc",

					"[VineClient] Request sent successfully to sidecar '{}': \
					 method='{}'",
					SideCarIdentifier,

					MethodForLog
				);

				let InnerResponse = Response.into_inner();

				// The application envelope carries its own correlation id; a
				// response for a different request must not settle this one.
				if InnerResponse.request_identifier != RequestIdentifier {
					return Err(VineError::Delivery(
						Delivery::ProtocolViolation(format!(
							"response id {} does not match request id {}",

							InnerResponse.request_identifier, RequestIdentifier
						)),
					));
				}

				// Read the error arm first: an error-only response with an
				// empty result must not become a JSON decode failure.
				match InnerResponse.error {
					Some(ErrorData) => {
						return Err(VineError::Delivery(
							Delivery::RemoteRefused {
								Code:ErrorData.code,

								Message:ErrorData.message,
							},
						));
					},

					None => {},
				}

				if InnerResponse.result.is_empty() {
					return Ok(Value::Null);
				}

				Ok({
					let Eliminated:Value = from_slice(&InnerResponse.result)
						.map_err(|Error| {
							VineError::Delivery(Delivery::ProtocolViolation(
								format!("result is not JSON: {}", Error),
							))
						})?;

					Eliminated
				})
			},

			Ok(Err(Status)) => {
				if crate::Error::Classification::IsTransportFailure(&Status) {
					RecordSideCarFailure(SideCarIdentifier, Generation);
				}

				Err(VineError::RPCError(format!("gRPC error: {}", Status)))
			},

			Err(_) => {
				RecordSideCarFailure(SideCarIdentifier, Generation);

				tokio::spawn(async move {
					let mut CancelRequest =
						tonic::Request::new(CancelOperationRequest {
							request_identifier_to_cancel:RequestIdentifier,
						});

					if crate::Security::AttachToken(&mut CancelRequest).is_err()

					{
						return;
					}

					match CancelClient.cancel_operation(CancelRequest).await {
						Err(Status) => {
							dev_log!(
								"grpc",

								"warn: [VineClient::SendRequest] \
								 CancelOperation after timeout for request {} \
								 failed: {}",
								RequestIdentifier,

								Status
							);
						},

						Ok(_) => {},
					}
				});

				Err(VineError::RequestTimeout {
					MethodName:MethodForLog,
					SideCarIdentifier:SideCarIdentifier.to_string(),
					TimeoutMilliseconds:TimeoutDuration.as_millis() as u64,
				})
			},
		}
	}

	/// Resolve when `Signal` becomes `true`; a closed channel pends forever.
	async fn WaitForCancel(mut Signal:watch::Receiver<bool>) {
		loop {
			if *Signal.borrow_and_update() {
				return;
			}

			if Signal.changed().await.is_err() {
				std::future::pending::<()>().await;
			}
		}
	}
}

/// Send a request and await its reply; `0` milliseconds selects
/// `Client::Shared::Default::Const`.
///
/// # Errors
///
/// Returns the error of `Cancellable::Fn`; this call cannot be cancelled.
pub async fn Fn(
	SideCarIdentifier:&str,

	Method:String,

	Parameters:Value,

	TimeoutMilliseconds:u64,
) -> Result<Value, VineError> {

	Cancellable::Fn(
		SideCarIdentifier,

		Method,

		Parameters,

		TimeoutMilliseconds,

		NeverCancelled(),
	)
	.await
}

/// A shared, always-`false` cancel signal whose sender is held alive for the
/// process lifetime, so `Fn` callers never observe a spurious cancellation.
fn NeverCancelled() -> watch::Receiver<bool> {

	static Signal:OnceLock<(watch::Sender<bool>, watch::Receiver<bool>)> =
		OnceLock::new();

	Signal.get_or_init(|| watch::channel(false)).1.clone()
}
