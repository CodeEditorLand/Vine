//! # Client::State::Shared::Shutdown: the process-wide shutdown flag
//!
//! ## Contract
//!
//! - `Const: AtomicBool = false`: set by `Store::Fn` once the embedder has
//!   issued `$shutdown`, read by `Load::Fn` in `SendNotification` and
//!   `SendRequest` before touching the wire.
//! - `MUST NOT` expose another access path: `Store` and `Load` are the only
//!   modules over `Const`.
//!
//! ## Limits
//!
//! - Does not wait for in-flight calls to settle and does not reset the flag.

/// Process-wide shutdown flag; `false` until `Store::Fn` sets it.
pub static Const: AtomicBool = AtomicBool::new(false);

pub mod Load;

pub mod Store;

use std::sync::atomic::AtomicBool;
