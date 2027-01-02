//! # Client::Dispatch::SendRequest::Cancellable: an RPC that can be cancelled
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Method>, <Parameters>, <TimeoutMilliseconds>,
//!   <CancelSignal>)` returns `Result<Value, VineError>`: races the call
//!   against `CancelSignal`, and on cancel sends `CancelOperation` for the
//!   request identifier in a spawned task.
//! - `MUST` return `Value::Null` for an empty result with no error arm.
//! - Refuses a pre-cancelled signal and a cancel during the call with
//!   `VineError::RequestCanceled` (`Result` + `match`).
//!
//! ## Limits
//!
//! - Does not guarantee the peer receives `CancelOperation` before it completes
//!   the call.
//!
//! Implementation detail: `WaitForCancel` is read by `Fn` alone, so it
//! lives here rather than at its own address.

mod WaitForCancel;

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
	SideCarIdentifier: &str,

	Method: String,

	Parameters: Value,

	TimeoutMilliseconds: u64,

	CancelSignal: watch::Receiver<bool>,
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
			MethodName: Method,
			SideCarIdentifier: SideCarIdentifier.to_string(),
		});
	}

	let TimeoutDuration = Duration::from_millis(if TimeoutMilliseconds > 0 {
		TimeoutMilliseconds
	} else {
		crate::Client::State::Shared::Limits::Default::Const
	});

	// The generation that owns the connection now. A completion is applied
	// only if it still belongs to this generation.
	let Generation = ConnectionGeneration(SideCarIdentifier);

	#[cfg(feature = "multiplexer")]
	{
		if crate::Client::Dispatch::StreamingEnabled::Fn() {
			match crate::Multiplexer::Core::Multiplexer::MultiplexerMultiplexer::Lookup(
				SideCarIdentifier,
			) {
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
									return Err(VineError::RequestTimeout {
										MethodName:Method,
										SideCarIdentifier:SideCarIdentifier
											.to_string(),
										TimeoutMilliseconds:Milliseconds,
									});
								},

								Err(Delivery::CanceledBeforeSend)

								| Err(Delivery::CanceledAfterSend) => {
									return Err(VineError::RequestCanceled {
										MethodName:Method,
										SideCarIdentifier:SideCarIdentifier
											.to_string(),
									});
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
		VineError::RPCError(format!("Failed to serialize parameters: {}", E))
	})?;

	ValidateMessageSize(&ParameterBytes)?;

	let Client =
		SIDECAR_CLIENTS.read(SideCarIdentifier, |_, Client| Client.clone());

	let Some(mut Client) = Client else {
		return Err(VineError::ClientNotConnected(
			SideCarIdentifier.to_string(),
		));
	};

	static Sequence: AtomicU64 = AtomicU64::new(1);

	let RequestIdentifier = Sequence.fetch_add(1, AO::Relaxed);

	let MethodForLog = Method.clone();

	let mut Request = tonic::Request::new(GenericRequest {
		method: Method,

		parameter: ParameterBytes,

		request_identifier: RequestIdentifier,
	});

	crate::Security::Token::AttachToken::Fn(&mut Request)?;

	let mut CancelClient = Client.clone();

	let Result_ = tokio::select! {
		Outcome = timeout(TimeoutDuration, Client.process_mountain_request(Request)) => Outcome,

		_ = WaitForCancel::Fn(CancelSignal) => {
			let _ = Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,

				async move {
					let mut CancelRequest = tonic::Request::new(
						CancelOperationRequest { request_identifier_to_cancel:RequestIdentifier },
					);

					if crate::Security::Token::AttachToken::Fn(&mut CancelRequest).is_err() {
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
				},
			)
			.expect("Vine task requires a Tokio runtime");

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

	use std::sync::atomic::{AtomicU64, Ordering as AO};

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
				return Err(VineError::Delivery(Delivery::ProtocolViolation(
					format!(
						"response id {} does not match request id {}",
						InnerResponse.request_identifier, RequestIdentifier
					),
				)));
			}

			// Read the error arm first: an error-only response with an
			// empty result must not become a JSON decode failure.
			match InnerResponse.error {
				Some(ErrorData) => {
					return Err(VineError::Delivery(Delivery::RemoteRefused {
						Code: ErrorData.code,

						Message: ErrorData.message,
					}));
				},

				None => {},
			}

			if InnerResponse.result.is_empty() {
				return Store::Foundation::State::Discard::Acks::Ack_With::Fn::<VineError>(
					Store::Foundation::State::Discard::Acks::Reason::DiscardReasonRow::New(
						"Vine:SendRequest:EmptyResult",
					),
				);
			}

			Ok({
				let Eliminated: Value = from_slice(&InnerResponse.result)
					.map_err(|Error| {
						VineError::Delivery(Delivery::ProtocolViolation(
							format!("result is not JSON: {}", Error),
						))
					})?;

				Eliminated
			})
		},

		Ok(Err(Status)) => {
			if crate::Error::Classification::IsTransportFailure::Fn(&Status) {
				RecordSideCarFailure(SideCarIdentifier, Generation);
			}

			Err(VineError::RPCError(format!("gRPC error: {}", Status)))
		},

		Err(_) => {
			RecordSideCarFailure(SideCarIdentifier, Generation);

			let _ = Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					let mut CancelRequest =
						tonic::Request::new(CancelOperationRequest {
							request_identifier_to_cancel: RequestIdentifier,
						});

					if crate::Security::Token::AttachToken::Fn(
						&mut CancelRequest,
					)
					.is_err()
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
				},
			)
			.expect("Vine task requires a Tokio runtime");

			Err(VineError::RequestTimeout {
				MethodName: MethodForLog,
				SideCarIdentifier: SideCarIdentifier.to_string(),
				TimeoutMilliseconds: TimeoutDuration.as_millis() as u64,
			})
		},
	}
}

use std::time::Duration;

use serde_json::{Value, from_slice, to_vec};
use tokio::{sync::watch, time::timeout};

use crate::{
	Client::{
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
	Generated::{CancelOperationRequest, GenericRequest},
	dev_log,
};
