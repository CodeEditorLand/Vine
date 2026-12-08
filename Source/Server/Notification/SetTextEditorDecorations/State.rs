//! # Notification::SetTextEditorDecorations::State: the process-wide queue
//!
//! ## What this is
//!
//! The one initialised channel for this notification, so the drain task exists
//! once per process rather than once per call.
//!
//! ## What it refuses
//!
//! - A second queue: `OnceLock` is initialised by the first call and every
//!   later caller shares it.

use std::sync::OnceLock;

use super::Channel;

pub(crate) static Const:OnceLock<Channel::Struct> = OnceLock::new();
