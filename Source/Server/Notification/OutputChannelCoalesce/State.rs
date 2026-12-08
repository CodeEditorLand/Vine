//! # OutputChannelCoalesce::State: the process-wide queue
//!
//! ## What this is
//!
//! The one initialised channel for output coalescing, so the flusher exists
//! once per process.
//!
//! ## What it refuses
//!
//! - A second queue: `OnceLock` is initialised by the first call.

use std::sync::OnceLock;

use super::Channel;

pub(crate) static Const:OnceLock<Channel::Struct> = OnceLock::new();
