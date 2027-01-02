//! # Vine::Multiplexer::Core::Support::ReadPump: drain the inbound stream
//!
//! ## Contract
//!
//! - `Fn(<Stream>, <State>)`: drains the inbound side of the bidirectional
//!   stream; notifications fan out to the process-wide broadcast, responses
//!   wake the parked `Request` future, cancellations settle the matching
//!   pending request, reverse-RPC requests dispatch to the installed
//!   `RequestHandlerFn::RequestHandlerFunction` on a bounded task.
//! - `MUST` log and skip a malformed frame, never map it to a null value.
//! - `MUST` settle every waiting caller with an explicit, typed outcome when
//!   the stream ends and deregister this instance.
//!
//! ## Limits
//!
//! - One read pump per opened stream; it ends when the stream ends.

/// Drains the inbound side of the bidirectional stream.
///
/// Notifications fan out to the process-wide broadcast; responses wake the
/// parked `Request` future; cancellations settle the matching pending request;
/// reverse-RPC requests dispatch to the installed
/// `RequestHandlerFn::RequestHandlerFunction` on a bounded task. A malformed
/// frame is logged and skipped, never mapped to a null value.
pub(in crate::Multiplexer) async fn Fn(
	mut Stream: Streaming<Envelope>,

	State: Arc<Multiplexer>,
) {
	while let Some(FrameResult) = Stream.next().await {
		let Frame = V!(Take_Ok(FrameResult, Frame, Status, {
			dev_log!(
				"grpc",
				"[Vine::Multiplexer] read err on {}: {}",
				State.SideCarIdentifier,
				Status
			);

			break;
		}));

		let Payload = V!(Take_Some_Or(Frame.payload, Payload, {
			dev_log!(
				"grpc",
				"warn: [Vine::Multiplexer] dropping envelope with no payload \
				 sidecar={}",
				State.SideCarIdentifier
			);

			continue;
		}));

		match Payload {
			Payload::Notification(Notification) => {
				let Parameters: serde_json::Value =
					if Notification.parameter.is_empty() {
						serde_json::Value::Null
					} else {
						V!(Take_Ok(
							serde_json::from_slice(&Notification.parameter),
							Value,
							Error,
							{
								dev_log!(
									"grpc",
									"warn: [Vine::Multiplexer] malformed \
								 notification method={} sidecar={}: {}",
									Notification.method,
									State.SideCarIdentifier,
									Error
								);

								continue;
							}
						))
					};

				crate::Client::Dispatch::PublishNotification::Fn(
					&State.SideCarIdentifier,

					&Notification.method,

					&Parameters,

					crate::Client::Contract::NotificationFrame::Direction::NotificationFrameDirectionEnum::Inbound,
				);
			},

			Payload::Response(Response) => {
				match State.Pending.Remove(Response.request_identifier) {
					Some(Sender) => {
						let _ = Sender.send(Response);
					},

					None => {
						dev_log!(
							"grpc",
							"warn: [Vine::Multiplexer] response id={} has no \
							 pending entry sidecar={}",
							Response.request_identifier,
							State.SideCarIdentifier
						);
					},
				}
			},

			Payload::Request(Request) => {
				let RequestIdentifier = Request.request_identifier;

				let Handler =
					State.Handler.lock().clone().or_else(|| {
						Registry::RequestHandler::Const.lock().clone()
					});

				let Handler = V!(Let_Some(Handler, Handler, {
					SendErrorResponse::Fn(
						&State,
						RequestIdentifier,
						Codes::CodeUnimplemented::Const,
						"no reverse request handler is installed",
					);

					continue;
				}));

				let Permit = V!(Take_Ok_Or(
					State.Reverse.clone().try_acquire_owned(),
					Permit,
					_,
					{
						SendErrorResponse::Fn(
							&State,
							RequestIdentifier,
							Codes::CodeOverloaded::Const,
							"reverse request budget is exhausted",
						);

						continue;
					}
				));

				let Sink = State.Sink.clone();

				let SideCarIdentifier = State.SideCarIdentifier.clone();

				let ResponseFuture = Handler(Request);

				let _ = Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
						// The permit is released when this task ends.
						let _Permit = Permit;

						let mut Response = ResponseFuture.await;

						if Response.request_identifier != RequestIdentifier {
							dev_log!(
								"grpc",
								"warn: [Vine::Multiplexer] handler returned id={} \
								 for request id={}; refusing the mismatched \
								 correlation",
								Response.request_identifier,
								RequestIdentifier
							);

							Response.request_identifier = RequestIdentifier;
						}

						if Sink
							.send(Envelope {
								channel_id: 0,

								payload: Some(Payload::Response(Response)),
							})
							.await
							.is_err()
						{
							dev_log!(
								"grpc",
								"[Vine::Multiplexer] sink closed before response \
								 id={} sidecar={}",
								RequestIdentifier,
								SideCarIdentifier
							);
						}
					},
				)
				.expect("Vine task requires a Tokio runtime");
			},

			Payload::Cancel(Cancel) => {
				match State.Pending.Remove(Cancel.request_identifier_to_cancel)
				{
					Some(Sender) => {
						let _ = Sender.send(GenericResponse {
							error: Some(RpcError {
								code: Codes::CodeCanceled::Const,

								data: Vec::new(),

								message: "cancelled by peer".into(),
							}),

							request_identifier: Cancel
								.request_identifier_to_cancel,

							result: Vec::new(),
						});
					},

					None => {
						dev_log!(
							"grpc",
							"warn: [Vine::Multiplexer] cancel id={} has no \
							 pending entry sidecar={}",
							Cancel.request_identifier_to_cancel,
							State.SideCarIdentifier
						);
					},
				}
			},
		}
	}

	State.Closed.store(true, Ordering::Release);

	// Settle every waiting caller with an explicit, typed outcome.
	State.Pending.FailAll(Codes::CodeStreamClosed::Const, "stream closed");

	Multiplexer::DeregisterIf(&State.SideCarIdentifier, &State);

	dev_log!(
		"grpc",
		"[Vine::Multiplexer] closed sidecar={}",
		State.SideCarIdentifier
	);
}

use std::sync::{Arc, atomic::Ordering};

use futures_util::StreamExt;
use tonic::Streaming;

use crate::{
	Generated::{Envelope, GenericResponse, RpcError, envelope::Payload},
	Multiplexer::{
		Core::Codes,
		Core::Multiplexer::MultiplexerMultiplexer as Multiplexer,
		Core::Registry,
		Core::Support::SendErrorResponse,
	},
	dev_log,
};
