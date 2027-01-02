//! # Vine::Server::Notification::Actions::Command::RegisterCommand::State: the process-wide queue
//!
//! ## Contract
//!
//! - `Const`: the single `OnceLock` holding the registration queue handle.
//! - `MUST` yield the same handle to every caller after first initialisation
//!   (mechanism: `OnceLock`).
//!
//! ## Limits
//!
//! - Does not initialise itself: the first `GetOrInitChannel::Fn` call does,
//!   and that call must happen inside a Tokio runtime (`tokio::spawn`).

/// Process-wide registration queue handle; initialised on first use.
pub(crate) static Const: OnceLock<Channel::RegisterCommandChannelRow> =
	OnceLock::new();

use std::sync::OnceLock;

use super::Channel;
