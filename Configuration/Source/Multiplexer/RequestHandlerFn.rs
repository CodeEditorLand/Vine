//! # Vine::Multiplexer::Core::RequestHandlerFn: inbound reverse-RPC handler type
//!
//! ## Contract
//!
//! - `RequestHandlerFunction`: handler for inbound reverse-RPC `Request`
//!   frames; the embedder (Mountain) installs one process-wide via
//!   `Multiplexer::MultiplexerMultiplexer::InstallRequestHandler`, and the read
//!   pump invokes it for every inbound `Payload::Request` and pushes the
//!   returned `GenericResponse` back over the stream under the original
//!   correlation id.
//!
//! ## Limits
//!
//! - A type alias only; dispatch policy lives in the read pump.

/// Handler for inbound reverse-RPC `Request` frames.
pub type RequestHandlerFunction = Arc<
	dyn Fn(
			GenericRequest,
		) -> futures::future::BoxFuture<'static, GenericResponse>
		+ Send
		+ Sync,
>;

use std::sync::Arc;

use crate::Generated::{GenericRequest, GenericResponse};
