//! # DecorationTypeLifecycle::Channel: the queue handle
//!
//! ## What this is
//!
//! The sending half of the decoration queue.
//!
//! ## What it refuses
//!
//! - A spawn per call: the flusher task is started once by `State`, so a call
//!   only enqueues.

use tokio::sync::mpsc::UnboundedSender;

use super::Item;

pub struct Struct {

	pub(crate) Sender:UnboundedSender<Item::Struct>,
}
