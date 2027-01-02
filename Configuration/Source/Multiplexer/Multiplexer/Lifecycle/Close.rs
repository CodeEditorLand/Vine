//! # Vine::Multiplexer::Core::Multiplexer::Lifecycle::Close: close one multiplexer
//!
//! ## Contract
//!
//! - `Fn(self)`: stops the read pump, settles every waiting request with a
//!   typed `StreamClosed`, and removes the registry entry only if it is still
//!   this instance.
//!
//! ## Limits
//!
//! - Idempotent: a second call returns immediately.

impl MultiplexerMultiplexer {
	/// Close this multiplexer: stop the read pump, settle every waiting
	/// request with a typed `StreamClosed`, and remove the registry entry only
	/// if it is still this instance.
	pub fn Close(self: &Arc<Self>) {
		if self.Closed.swap(true, Ordering::AcqRel) {
			return;
		}

		match self.ReadTask.lock().take() {
			Some(Handle) => {
				Handle.abort();
			},

			None => {},
		}

		self.Pending.FailAll(
			Codes::CodeLocalClose::Const,
			"multiplexer closed locally",
		);

		Self::DeregisterIf(&self.SideCarIdentifier, self);

		dev_log!(
			"grpc",
			"[Vine::Multiplexer] closed locally sidecar={}",
			self.SideCarIdentifier
		);
	}
}

use std::sync::{Arc, atomic::Ordering};

use crate::{Multiplexer::Core::Codes, dev_log};
use super::super::MultiplexerMultiplexer;
