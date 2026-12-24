//! # Client::State::Shared::Shutdown::Store: set the flag
//!
//! ## Contract
//!
//! - `Fn(<Value>)`: stores `Value` into `Const` with `Ordering::Relaxed`;
//!   `MarkShutdown` is the only caller and stores `true`.
//!
//! ## Limits
//!
//! - Does not refuse `false`: the signature accepts any `bool` and the body
//!   stores it, so a caller passing `false` clears the flag.

use std::sync::atomic::Ordering;

use super::Const;

/// Store `Value` into the process-wide shutdown flag.
pub fn Fn(Value:bool) { Const.store(Value, Ordering::Relaxed); }
