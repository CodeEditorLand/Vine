//! Per-channel coalescing buffer for `outputChannel.append` notifications.
//!
//! Cocoon's Git extension emits 30+ `append` notifications per `git status`
//! (one per `[trace] [OperationManager][...]` line, one per executed
//! sub-command). Each one previously crossed the gRPC boundary, fired its
//! own renderer event, and wrote its own dev_log entry. For a workspace
//! with the Git extension actively probing on file changes, this alone
//! accounted for ~1.9k lines of one 28k-line session log.
//!
//! This atom buffers appends per-channel for a short window
//! (`Window::Const`) and flushes the concatenated payload as a single
//! renderer emit + a single dev_log line. The downstream Output panel
//! still sees identical text - just delivered in larger chunks.
//!
//! ## Why this is safe
//!
//! - Per-channel buffer means ordering is preserved within a channel.
//! - Append-only semantics mean partial-payload visibility cannot expose torn
//!   writes - the buffered text is always a prefix of the eventual full
//!   payload.
//! - The flusher task running on the tokio runtime keeps the same back-pressure
//!   shape the per-call path had.
//!
//! ## Disable hook
//!
//! `OutputCoalesce=0` reverts to per-append emit (debugging
//! synchronisation issues where a single append must be flushed
//! immediately to disk).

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
