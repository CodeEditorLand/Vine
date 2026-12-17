//! # Client::SendRequest: send a request and await the reply
//!
//! ## What this is
//!
//! Validates method-name length and message size, prefers the streaming
//! multiplexer when `LAND_VINE_STREAMING=1` and the `multiplexer` feature are
//! on (falling through to unary only when the stream attempt was provably not
//! sent), enforces a per-call deadline and updates per-connection metadata.
//! `FnCancellable` adds a `watch` cancel signal (`CancelOperation` sent,
//! `RequestCanceled` returned); a non-zero timeout is used as given, `0` uses
//! `Policy::RequestTimeoutMs`.
//!
//! ## What it refuses
//!
//! - An oversized method name or message, a timeout (`RequestTimeout`), a
//!   cancellation (`RequestCanceled`), and sends after `MarkShutdown`.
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
	//! ## What this is
	//!
	//! The cancellable form of `Client::SendRequest::Fn`: the call races a
	//! watch signal, so a cancelled request returns rather than waiting out its
	//! deadline.
	//!
	//! ## Why it exists
	//!
	//! The language-feature path can be abandoned by the editor (a hover
	//! superseded by a keystroke), and a request that cannot be abandoned holds
	//! a worker until the timeout.
	//!
	//! ## What it refuses
	//!
	//! - A silent cancellation: a cancelled call returns an error naming the
	//!   cancellation rather than a timeout.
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
												SideCarIdentifier:
													SideCarIdentifier
														.to_string(),
												MethodName:Method,
												TimeoutMilliseconds:
													Milliseconds,
											},
										);
									},

									Err(Delivery::CanceledBeforeSend)
									| Err(Delivery::CanceledAfterSend) => {
										return Err(
											VineError::RequestCanceled {
												SideCarIdentifier:
													SideCarIdentifier
														.to_string(),
												MethodName:Method,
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

				let ResultValue:Value = from_slice(&InnerResponse.result)
					.map_err(|Error| {
						VineError::Delivery(Delivery::ProtocolViolation(
							format!("result is not JSON: {}", Error),
						))
					})?;

				Ok(ResultValue)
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
					match CancelClient
						.cancel_operation(CancelOperationRequest {
							request_identifier_to_cancel:RequestIdentifier,
						})
						.await
					{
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
					SideCarIdentifier:SideCarIdentifier.to_string(),
					MethodName:MethodForLog,
					TimeoutMilliseconds:TimeoutDuration.as_millis() as u64,
				})
			},
		}
	}

	/// A shared, always-`false` cancel signal whose sender is held alive for
	/// the process lifetime, so `Fn` callers never observe a spurious
	/// cancellation.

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

/// Send a request and await a response. Validates method-name length and
/// message size, prefers the streaming multiplexer wh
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

fn NeverCancelled() -> watch::Receiver<bool> {
	static Signal:OnceLock<(watch::Sender<bool>, watch::Receiver<bool>)> =
		OnceLock::new();

	Signal.get_or_init(|| watch::channel(false)).1.clone()
}
