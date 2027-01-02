//! # Vine::Multiplexer::Core::Registry::RequestHandler: the global reverse-RPC handler
//!
//! ## Contract
//!
//! - `Const`: process-wide reverse-RPC request handler; read lazily by every
//!   read pump on each inbound `Request` frame so installation order relative
//!   to `Open` does not matter.
//!
//! ## Limits
//!
//! - One handler per process; installing replaces the previous one.

lazy_static! {

	/// Process-wide reverse-RPC request handler. Read lazily by every
	/// read pump on each inbound `Request` frame so installation order
	/// relative to `Open` does not matter.
	pub(in crate::Multiplexer) static ref Const:Mutex<Option<RequestHandlerFn::RequestHandlerFunction>> =
		Mutex::new(None);
}

use lazy_static::lazy_static;
use parking_lot::Mutex;

use super::super::RequestHandlerFn;
