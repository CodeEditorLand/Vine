//! # Vine::Host::RendererEmitter: cheap-to-clone renderer event sink
//!
//! ## Contract
//!
//! - `HostRendererEmitter`: emits `Payload` on the renderer's `Channel`;
//!   embedders without a renderer leave this a no-op.
//!
//! ## Limits
//!
//! - Cheap to clone; handlers capture an `Arc<dyn
//!   RendererEmitter::HostRendererEmitter>` once and reuse it across awaits.

/// Cheap-to-clone renderer event sink.
///
/// Handlers with long-lived flushers (the channel-drain coalescers used by
/// `ProgressReport`, `DecorationTypeLifecycle`, `OutputChannelCoalesce`)
/// capture an `Arc<dyn RendererEmitter::HostRendererEmitter>` once and reuse it
/// across awaits. Embedders implement this trait on a tiny struct that holds
/// whatever transport handle is needed (e.g. `tauri::AppHandle`), independent
/// of the full [`super::VineHost::HostVineHost`] surface.
pub trait HostRendererEmitter: Send + Sync + 'static {
	/// Emits `Payload` on the renderer's `Channel`. Embedders without a
	/// renderer leave this a no-op.
	fn Emit(&self, Channel: &str, Payload: Value);
}

use serde_json::Value;
