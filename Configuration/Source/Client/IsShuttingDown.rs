//! # Client::IsShuttingDown: the client shutdown flag
//!
//! ## What this is
//!
//! Reads the global Vine-client shutdown flag from `Shared::Shutdown`, so
//! callers can tell whether the client has been marked shutting down.
//!
//! ## What it refuses
//!
//! - Nothing: it is a plain flag read; the flag is set only by
//!   `Client::MarkShutdown`.

use crate::Client::Shared;

/// Whether the Vine client has been marked shutting down.
pub fn Fn() -> bool { Shared::Shutdown::Load::Fn() }
