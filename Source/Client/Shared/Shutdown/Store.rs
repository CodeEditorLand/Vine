//! # Shared::Shutdown::Store: set the flag
//!
//! ## What this is
//!
//! Records that the client is shutting down.
//!
//! ## What it refuses
//!
//! - A clearing write: `true` is the only value any caller stores.

use std::sync::atomic::Ordering;

use super::Const;

pub fn Fn(Value:bool) { Const.store(Value, Ordering::Relaxed); }
