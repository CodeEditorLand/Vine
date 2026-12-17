//! # OutputChannelCoalesce::Channel: the queue handle
//!
//! ## What this is
//!
//! The sending half of the coalescing queue; each entry carries the emitter
//! that will flush it.
//!
//! ## What it refuses
//!
//! - A spawn per call: the flusher is started once by `State`.

use std::sync::Arc;

use tokio::sync::mpsc::UnboundedSender;

use crate::Host::RendererEmitter;

use super::Item;

pub(crate) struct Struct {

	pub(crate) Sender:UnboundedSender<(Arc<dyn RendererEmitter>, Item::Struct)>,
}
