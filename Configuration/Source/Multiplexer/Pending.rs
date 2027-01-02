//! # Vine::Multiplexer::State::Pending: bounded pending requests with RAII cleanup
//!
//! ## Contract
//!
//! - `MultiplexerPending`: correlation map from request identifier to the
//!   one-shot sender that wakes the awaiting caller, plus the hard ceiling
//!   `Limit` on live entries.
//! - `TryInsert::Fn(<Identifier>, <Sender>) -> Option<Lease::PendingLease>`:
//!   reserves a slot and inserts; `None` once `Limit` entries are live or the
//!   identifier is already present.
//! - `Remove::Fn(<Identifier>) -> Option<Sender>`: removes the entry and
//!   decrements the counter only when one was present; `MUST` be the only place
//!   the counter is decremented.
//! - `MUST` remove a live entry exactly once: a `Lease::PendingLease`'s `Drop`
//!   calls `Remove`.
//!
//! ## Limits
//!
//! - `Len::Fn()` counts the map by scan; it is a diagnostic, not a snapshot
//!   taken under the counter.
//!
//! Because: manual insert/remove on each exit path leaked an entry when a
//! future was dropped while waiting for queue capacity; a `Lease` covers
//! success, error, timeout, cancellation and task abort with one rule.

/// The pending-request correlation map.
pub struct MultiplexerPending {
	/// Live requests: identifier to the sender that wakes the caller.
	Map: BBTreeMap<u64, oneshot::Sender<GenericResponse>>,

	/// Hard ceiling on live entries.
	Limit: usize,

	/// Reserved slots, kept in step with `Map` by `TryInsert`/`Remove`.
	Used: AtomicUsize,
}

#[path = "Pending/FailAll.rs"]
pub mod FailAll;

#[path = "Pending/IsEmpty.rs"]
pub mod IsEmpty;

#[path = "Pending/Lease.rs"]
pub mod Lease;

#[path = "Pending/Len.rs"]
pub mod Len;

#[path = "Pending/New.rs"]
pub mod New;

#[path = "Pending/Remove.rs"]
pub mod Remove;

#[path = "Pending/TryInsert.rs"]
pub mod TryInsert;

#[cfg(test)]
#[path = "Pending/Test.rs"]
mod Test;

use std::sync::{Arc, atomic::AtomicUsize};

use bbtree::BBTreeMap;
use tokio::sync::oneshot;

use crate::Generated::GenericResponse;
