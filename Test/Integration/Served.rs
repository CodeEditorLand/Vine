//! # Integration::Served: the bound loopback server handle

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

/// Bound loopback server address, shutdown trigger, join handle and call count.
pub(super) struct Served {
	pub(super) Addr:SocketAddr,

	pub(super) Shutdown:tokio::sync::oneshot::Sender<()>,

	pub(super) Task:tokio::task::JoinHandle<Result<(), tonic::transport::Error>>,

	pub(super) Cocoon_Calls:Arc<AtomicUsize>,
}
