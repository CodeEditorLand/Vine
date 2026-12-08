//! # Shared::Shutdown::Load: read the flag
//!
//! ## What this is
//!
//! Whether the client has begun shutting down.
//!
//! ## What it refuses
//!
//! - A stale read: `Relaxed` is enough because every send path reads it again
//!   immediately before acting.

use std::sync::atomic::Ordering;

use super::Const;

pub fn Fn() -> bool { Const.load(Ordering::Relaxed) }
