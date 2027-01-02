//! # Vine::Server::Notification::UI::Progress::ProgressReport::State: the process-wide queue
//!
//! ## Contract
//!
//! - `Const`: the single `OnceLock` holding the progress queue handle.
//! - `MUST` yield the same handle to every caller after first initialisation
//!   (mechanism: `OnceLock`).
//!
//! ## Limits
//!
//! - Does not initialise itself: the first `GetOrInitChannel::Fn` call does,
//!   and that call must happen inside a Tokio runtime (`tokio::spawn`).

/// Process-wide progress queue handle; initialised on first use.
pub(crate) static Const: OnceLock<Channel::ProgressReportChannelRow> =
	OnceLock::new();

use std::sync::OnceLock;

use super::Channel;
