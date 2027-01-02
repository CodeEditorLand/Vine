//! # Vine::Server::Notification::UI::Output::OutputChannelCoalesce::State: the process-wide queue
//!
//! ## Contract
//!
//! - `Const`: the single `OnceLock` holding the coalescing queue handle.
//! - `MUST` yield the same handle to every caller after first initialisation
//!   (mechanism: `OnceLock`).
//!
//! ## Limits
//!
//! - Does not initialise itself: the first `Drain::Fn` call does, inside a
//!   Tokio runtime.

/// Process-wide coalescing queue handle; initialised on first use.
pub(crate) static Const: OnceLock<Channel::OutputChannelCoalesceChannelRow> =
	OnceLock::new();

use std::sync::OnceLock;

use super::Channel;
