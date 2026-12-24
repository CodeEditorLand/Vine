//! # Client::State::Shared::Shutdown::Load: read the flag
//!
//! ## Contract
//!
//! - `Fn() -> bool`: returns `Const.load(Ordering::Relaxed)`.
//! - `MUST NOT` clear the flag.
//!
//! ## Limits
//!
//! - Does not provide acquire/release ordering: the load is `Relaxed`, so it is
//!   a hint of shutdown rather than a synchronisation edge.

use std::sync::atomic::Ordering;

use super::Const;

/// Whether the client has been marked shutting down.
pub fn Fn() -> bool { Const.load(Ordering::Relaxed) }
