//! # Vine::Server::Notification::Actions::Support::Batch::OwnerKey: stable emitter identity
//!
//! ## Contract
//!
//! - `Fn(<Emitter>) -> usize`: stable pointer identity for one `Arc<dyn
//!   RendererEmitter>` so coalescer buffers keyed by it do not merge or
//!   cross-route two hosts.
//!
//! ## Limits
//!
//! - Valid only while the `Arc` allocation is alive; a recycled address can
//!   reuse a key.

/// A stable identity for one renderer emitter.
///
/// Buffers are keyed by this so two hosts sharing a coalescer cannot have their
/// events merged or routed to each other's emitter.
pub fn Fn(Emitter: &Arc<dyn RendererEmitter>) -> usize {
	Arc::as_ptr(Emitter) as *const () as usize
}

use std::sync::Arc;

use crate::Host::RendererEmitter::HostRendererEmitter as RendererEmitter;
