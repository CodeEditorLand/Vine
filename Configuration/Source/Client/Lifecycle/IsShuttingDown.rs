//! # Client::Lifecycle::IsShuttingDown: the client shutdown flag
//!
//! ## Contract
//!
//! - `Fn() -> bool`: reads the process-wide flag in `Shared::Shutdown::Const`
//!   through `Shared::Shutdown::Load::Fn`.
//! - `MUST NOT` set the flag; only `Client::Lifecycle::MarkShutdown` stores it.
//!
//! ## Limits
//!
//! - Does not synchronise with other threads beyond the `Relaxed` load, and
//!   does not report which shutdown source set the flag.

use crate::Client::State::Shared;

/// Whether the Vine client has been marked shutting down.
pub fn Fn() -> bool { Shared::Shutdown::Load::Fn() }
