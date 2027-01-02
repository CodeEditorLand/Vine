//! # Vine::Multiplexer::Core::Multiplexer::Registry::InstallHandler: instance handler
//!
//! ## Contract
//!
//! - `Fn(&self, <Handler>)`: installs a handler for this multiplexer only; the
//!   read pump prefers it over the process-wide handler.
//!
//! ## Limits
//!
//! - Replaces any previously installed instance handler.

impl MultiplexerMultiplexer {
	/// Install a handler for this multiplexer only.
	///
	/// The read pump prefers an instance handler over the process-wide one, so
	/// two sessions can dispatch reverse requests to different implementations.
	pub fn InstallHandler(
		&self,

		Handler: RequestHandlerFn::RequestHandlerFunction,
	) {
		*self.Handler.lock() = Some(Handler);
	}
}

use crate::Multiplexer::Core::RequestHandlerFn;
use super::super::MultiplexerMultiplexer;
