//! # Vine::Host::IPCProvider: cross-channel IPC provider seam
//!
//! ## Contract
//!
//! - `Trait`: cross-channel IPC provider abstraction.
//!
//! ## Limits
//!
//! - Mirrors the shape of `Common::IPC::IPCProvider` so consumers can swap
//!   between the two with a single `use` change. Kept local to Vine to avoid
//!   pulling `Common` into the dependency graph.

/// Cross-channel IPC provider abstraction.
///
/// Mirrors the shape of `Common::IPC::IPCProvider` so consumers can
/// swap between the two with a single `use` change. Kept local to Vine to
/// avoid pulling `Common` into the dependency graph.
pub trait HostIPCProvider: Send + Sync {
	/// Sends a request on the named channel and waits for a JSON response.
	fn SendRequest(
		&self,

		Channel:&str,

		Payload:Value,
	) -> futures::future::BoxFuture<'_, crate::Error::Result::ErrorResultType<Value>>;

	/// Fire-and-forget notification on the named channel.
	/// `Method` is the gRPC method name inside the channel (e.g.
	/// `"$onDidChangeBreakpoints"`).
	fn SendNotification(&self, Channel:&str, Method:&str, Payload:Value);
}

use serde_json::Value;
