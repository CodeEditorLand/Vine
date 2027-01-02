//! # Vine::Multiplexer::Core::Multiplexer::Registry::InstallRequestHandler: global handler
//!
//! ## Contract
//!
//! - `Fn(<Handler>)`: installs the process-wide handler for inbound reverse-RPC
//!   `Request` frames, replacing any previously installed handler.
//!
//! ## Limits
//!
//! - One process-wide handler; per-instance handlers take precedence.

impl MultiplexerMultiplexer {
	/// Install the process-wide handler for inbound reverse-RPC
	/// `Request` frames. The Multiplexer cannot depend on the
	/// embedder's dispatch tree, so the embedder injects it here
	/// (Mountain does this at gRPC-service construction). Replaces any
	/// previously installed handler.
	pub fn InstallRequestHandler(
		Handler: RequestHandlerFn::RequestHandlerFunction,
	) {
		*Registry::RequestHandler::Const.lock() = Some(Handler);
	}
}

use crate::Multiplexer::{Core::Registry, Core::RequestHandlerFn};
use super::super::MultiplexerMultiplexer;
