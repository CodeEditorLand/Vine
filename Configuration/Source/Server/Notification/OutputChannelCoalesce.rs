//! # Vine::Server::Notification::OutputChannelCoalesce: per-channel append buffer
//!
//! ## What this is
//!
//! Buffers `outputChannel.append` payloads per channel for a short window and
//! flushes the concatenated text as one renderer emit + one dev-log line,
//! preserving per-channel order and append-only visibility; `OutputCoalesce=0`
//! reverts to per-append emit.
//!
//! ## What it refuses
//!
//! - Nothing locally: buffered text is always a prefix of the full payload, so
//!   a partial flush cannot expose torn writes.

use std::{
	collections::HashMap,
	sync::{Arc, Mutex as StandardMutex, OnceLock},
	time::Duration,
};

use serde_json::{Value, json};

use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

use crate::{Host::RendererEmitter, dev_log};

pub mod Channel;

pub mod Disabled;

pub mod Drain;

pub mod Flush;

pub mod Item;

pub mod Limit;

pub mod State;

pub mod Window;

/// What happened to a submitted append.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {

	/// The coalescer owns the item and will flush it within `Window::Const`.
	Queued,

	/// Coalescing is disabled: the caller must flush inline.
	Disabled,

	/// The flusher is gone: the caller must flush inline or drop explicitly.
	Closed,
}

/// Submit a pending append for coalescing.
pub fn Submit(
	Emitter:Arc<dyn RendererEmitter>,

	Channel:String,

	Value:String,
) -> Outcome {

	if Disabled::Fn() {
		return Outcome::Disabled;
	}

	let Ch = Drain::Fn();

	match Ch.Sender.send((Emitter, Item::Struct { Channel, Value })) {
		Ok(()) => Outcome::Queued,

		Err(_) => Outcome::Closed,
	}
}

/// Submit a pending append for coalescing. Returns `true` when the item was
/// enqueued (the coalescer flushes within `Window::Const`), `false` when the
/// caller must flush inline - coalescing is disabled or the flusher is gone.
pub fn Fn(
	Emitter:Arc<dyn RendererEmitter>,

	Channel:String,

	Value:String,
) -> bool {

	Submit(Emitter, Channel, Value) == Outcome::Queued
}
