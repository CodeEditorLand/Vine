//! # Client::SendRequest::Cancellable: an RPC that can be cancelled
//!
//! ## What this is
//!
//! The cancellable form of `Client::SendRequest::Fn`: the call races a watch
//! signal, so a cancelled request returns rather than waiting out its deadline.
//!
//! ## Why it exists
//!
//! The language-feature path can be abandoned by the editor (a hover superseded
//! by a keystroke), and a request that cannot be abandoned holds a worker until
//! the timeout.
//!
//! ## What it refuses
//!
//! - A silent cancellation: a cancelled call returns an error naming the
//!   cancellation rather than a timeout.
//!
//! Implementation detail: `WaitForCancel` is read by `Fn` alone, so it lives
//! here rather than at its own address.

use std::{sync::OnceLock, time::Duration};

use serde_json::{Value, from_slice, to_vec};
use tokio::{sync::watch, time::timeout};

use crate::{
	Client::{
		IsShuttingDown,
		Shared::{
			DEFAULT_TIMEOUT_MS,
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
			SideCarIdentifier:SideCarIdentifier.to_string(),
			MethodName:Method,
		});
	}

	let TimeoutDuration = Duration::from_millis(if TimeoutMilliseconds > 0 {
		TimeoutMilliseconds
	} else {
		DEFAULT_TIMEOUT_MS
	});

	#[cfg(feature = "multiplexer")]
	{
		if std::env::var("LAND_VINE_STREAMING").as_deref() == Ok("1") {
			match crate::Multiplexer::Multiplexer::Lookup(SideCarIdentifier) {
				Some(Mux) => {
					match Mux.IsClosed() {
						false => {
							match Mux
								.Request(
									Method.clone(),
									Parameters.clone(),
									TimeoutDuration,
								)
								.await
							{
								Ok(Result_) => {
									UpdateSideCarActivity(SideCarIdentifier);

									return Ok(Result_);
								},

								Err(VineError::RequestTimeout { .. }) => {
									return Err(VineError::RequestTimeout {
										SideCarIdentifier:SideCarIdentifier
											.to_string(),
										MethodName:Method,
										TimeoutMilliseconds:TimeoutDuration
											.as_millis()
											as u64,
									});
								},

								Err(Error) => {
									dev_log!(
										"grpc",
										"warn: [VineClient::SendRequest] \
										 streaming send failed for '{}::{}' \
										 ({}); falling back to unary",
										SideCarIdentifier,
										Method,
										Error
									);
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

	let Client = SIDECAR_CLIENTS
		.get(SideCarIdentifier)
		.map(|Entry| Entry.value().clone());

	let Some(mut Client) = Client else {
		return Err(VineError::ClientNotConnected(
			SideCarIdentifier.to_string(),
		));
	};

	use std::sync::atomic::{AtomicU64, Ordering as AO};

	static REQ_SEQ:AtomicU64 = AtomicU64::new(1);

	let RequestIdentifier = REQ_SEQ.fetch_add(1, AO::Relaxed);

	let MethodForLog = Method.clone();

	let Request = GenericRequest {
		request_identifier:RequestIdentifier,

		method:Method,

		parameter:ParameterBytes,
	};

	let mut CancelClient = Client.clone();

	let Result_ = tokio::select! {
		Outcome = timeout(TimeoutDuration, Client.process_mountain_request(Request)) => Outcome,

		_ = WaitForCancel(CancelSignal) => {
			tokio::spawn(async move {
				match CancelClient
					.cancel_operation(CancelOperationRequest { request_identifier_to_cancel:RequestIdentifier })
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
			UpdateSideCarActivity(SideCarIdentifier);

			dev_log!(
				"grpc",
				"[VineClient] Request sent successfully to sidecar '{}': \
				 method='{}'",
				SideCarIdentifier,
				MethodForLog
			);

			let InnerResponse = Response.into_inner();

			let ResultBytes = InnerResponse.result;

			let ResultValue:Value = from_slice(&ResultBytes).map_err(|E| {
				VineError::RPCError(format!(
					"Failed to deserialize response: {}",
					E
				))
			})?;

			match InnerResponse.error {
				Some(ErrorData) => {
					return Err(VineError::RPCError(format!(
						"RPC error from sidecar: code={}, message={}",
						ErrorData.code, ErrorData.message
					)));
				},

				None => {},
			}

			Ok(ResultValue)
		},

		Ok(Err(Status)) => {
			RecordSideCarFailure(SideCarIdentifier);

			Err(VineError::RPCError(format!("gRPC error: {}", Status)))
		},

		Err(_) => {
			RecordSideCarFailure(SideCarIdentifier);

			tokio::spawn(async move {
				match CancelClient
					.cancel_operation(CancelOperationRequest {
						request_identifier_to_cancel:RequestIdentifier,
					})
					.await
				{
					Err(Status) => {
						dev_log!(
							"grpc",
							"warn: [VineClient::SendRequest] CancelOperation \
							 after timeout for request {} failed: {}",
							RequestIdentifier,
							Status
						);
					},

					Ok(_) => {},
				}
			});

			Err(VineError::RequestTimeout {
				SideCarIdentifier:SideCarIdentifier.to_string(),
				MethodName:MethodForLog,
				TimeoutMilliseconds:TimeoutDuration.as_millis() as u64,
			})
		},
	}
}

/// A shared, always-`false` cancel signal whose sender is held alive for the
/// process lifetime, so `Fn` callers never observe a spurious cancellation.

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
