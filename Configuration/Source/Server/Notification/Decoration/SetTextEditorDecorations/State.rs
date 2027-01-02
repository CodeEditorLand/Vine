//! # Vine::Server::Notification::UI::Decoration::SetTextEditorDecorations::State: the process-wide queue
//!
//! ## Contract
//!
//! - `Const`: the one `OnceLock<Channel::SetTextEditorDecorationsChannelRow>`
//!   for this notification, so the drain task exists once per process rather
//!   than once per call.
//! - Refuses a second queue: `OnceLock` keeps the first initialized value and
//!   every later caller shares it (mechanism: `OnceLock`).
//!
//! ## Limits
//!
//! - Does not initialize the channel itself; `GetOrInitChannel::Fn` calls
//!   `get_or_init`.

/// The process-wide decoration queue handle.
pub(crate) static Const: OnceLock<Channel::SetTextEditorDecorationsChannelRow> =
	OnceLock::new();

use std::sync::OnceLock;

use super::Channel;
