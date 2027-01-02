//! # Vine::Multiplexer::Core::Multiplexer: one multiplexer per sidecar connection
//!
//! ## Contract
//!
//! - `MultiplexerMultiplexer`: holds the outbound sink, the pending-request
//!   correlation map, the reverse-RPC permit budget, the optional per-instance
//!   handler, the detached read-pump handle and a shared-state shutdown flag.
//! - `Lifecycle`: `Open`, `Close`, `CloseAll`, `DeregisterIf`, `IsClosed`.
//! - `Registry`: `Lookup`, `InstallHandler`, `InstallRequestHandler`.
//! - `Send`: `Notify`, `Request`, `Cancel`, `SendCancel`.
//! - `Access`: `AllocateIdentifier`, `PendingCount`, `SideCarIdentifierBorrow`.
//! - Classification: operational multiplexer mechanism (sink, pending map,
//!   permit budget, read-pump handle), not a Container row.
//!
//! ## Limits
//!
//! - One multiplexer per sidecar connection; the stream is closed as a whole.

/// One multiplexer per sidecar connection. Holds the outbound sink,
/// the pending-request correlation map, and a shared-state shutdown
/// flag.
pub struct MultiplexerMultiplexer {
	/// Which sidecar this stream is paired with.
	pub(in crate::Multiplexer) SideCarIdentifier: String,

	/// Outbound frame queue, bounded by `Multiplexer::State::Limits::SinkCapacity::Const`.
	pub(in crate::Multiplexer) Sink: mpsc::Sender<Envelope>,

	/// Correlation map for outbound requests awaiting a response.
	pub(in crate::Multiplexer) Pending: Arc<Pending::MultiplexerPending>,

	/// Next correlation identifier; `AllocateIdentifier` refuses `u64::MAX`.
	pub(in crate::Multiplexer) NextRequestIdentifier: AtomicU64,

	/// Set once the stream closed locally or by the read pump.
	pub(in crate::Multiplexer) Closed: AtomicBool,

	/// Permits bounding concurrent inbound reverse-RPC tasks.
	pub(in crate::Multiplexer) Reverse: Arc<Semaphore>,

	/// Per-instance reverse-RPC handler, preferred over
	/// `Multiplexer::Core::Registry::RequestHandler::Const`.
	pub(in crate::Multiplexer) Handler:
		Mutex<Option<RequestHandlerFn::RequestHandlerFunction>>,

	/// Handle of the detached read pump, aborted by `Close`.
	pub(in crate::Multiplexer) ReadTask:
		Mutex<Option<tokio::task::JoinHandle<()>>>,
}

#[path = "Multiplexer/Access.rs"]
pub mod Access;

#[path = "Multiplexer/Lifecycle.rs"]
pub mod Lifecycle;

#[path = "Multiplexer/Registry.rs"]
pub mod Registry;

#[path = "Multiplexer/Send.rs"]
pub mod Send;

use std::sync::{
	Arc,
	atomic::{AtomicBool, AtomicU64},
};

use parking_lot::Mutex;
use tokio::sync::{Semaphore, mpsc};

use crate::{
	Generated::Envelope,
	Multiplexer::{State::Pending, Core::RequestHandlerFn},
};
