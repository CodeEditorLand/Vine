//! # Vine::Multiplexer::Core::Support::SendErrorResponse: queue an error response
//!
//! ## Contract
//!
//! - `Fn(<State>, <RequestIdentifier>, <Code>, <Message>)`: queues an error
//!   `Response` frame for `RequestIdentifier` on a detached task; used when an
//!   inbound reverse-RPC request is refused before a handler runs.
//!
//! ## Limits
//!
//! - The send result is discarded.

/// Queue an error `Response` frame for `RequestIdentifier` on a detached task.
///
/// Used when an inbound reverse-RPC request is refused before a handler runs
/// (no handler installed, or the reverse-task budget is exhausted); the send
/// result is discarded.
pub(in crate::Multiplexer) fn Fn(
	State: &Arc<Multiplexer>,

	RequestIdentifier: u64,

	Code: i32,

	Message: &str,
) {
	let Frame = Envelope {
		channel_id: 0,

		payload: Some(Payload::Response(GenericResponse {
			error: Some(RpcError {
				code: Code,

				data: Vec::new(),

				message: Message.to_string(),
			}),

			request_identifier: RequestIdentifier,

			result: Vec::new(),
		})),
	};

	let Sink = State.Sink.clone();

	let _ = Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			let _ = Sink.send(Frame).await;
		},
	)
	.expect("Vine task requires a Tokio runtime");
}

use std::sync::Arc;

use crate::{
	Generated::{Envelope, GenericResponse, RpcError, envelope::Payload},
	Multiplexer::Core::Multiplexer::MultiplexerMultiplexer as Multiplexer,
};
