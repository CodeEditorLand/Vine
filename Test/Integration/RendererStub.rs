//! # Integration::RendererStub: `RendererService` stub for calls, streams and watch

/// `RendererService` stub: echoes `Call` bytes, counts `Notify`/`Cancel`, and
/// answers one streamed request with one response on the same channel id.
pub(super) struct RendererStub {
	pub(super) Calls:Arc<AtomicUsize>,

	pub(super) Notifications:Arc<AtomicUsize>,

	pub(super) Cancels:Arc<AtomicUsize>,
}

#[path = "RendererStub/ImplRendererService.rs"]
mod ImplRendererService;

use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
