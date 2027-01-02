//! # Client::Lifecycle::IsShuttingDown: the client shutdown flag
//!
//! ## Contract
//!
//! - `Fn() -> bool`: reads the process-wide flag in `Client::State::Shared::Shutdown::Const`
//!   through `Client::State::Shared::Shutdown::Load::Fn`.
//! - `MUST NOT` set the flag; only `Client::Lifecycle::MarkShutdown` stores it.
//!
//! ## Limits
//!
//! - Does not synchronise with other threads beyond the `Relaxed` load, and
//!   does not report which shutdown source set the flag.

/// Whether the Vine client has been marked shutting down.
pub fn Fn() -> bool { Shared::Shutdown::Load::Fn() }

use crate::Client::State::Shared;
