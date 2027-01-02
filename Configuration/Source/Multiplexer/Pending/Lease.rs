//! # Vine::Multiplexer::State::Pending::Lease: one live pending entry
//!
//! ## Contract
//!
//! - `PendingLease`: one live pending entry; dropping it removes the entry and
//!   frees its slot through `ImplDrop`.
//! - Classification: operational RAII lease (Arc pending map + identifier), not
//!   a Container row.
//!
//! ## Limits
//!
//! - Holds the map and the identifier; no other state.

/// One live pending entry. Dropping it removes the entry and frees its slot.
pub struct PendingLease {
	/// The map the entry was inserted into.
	pub(super) Pending: Arc<Pending>,

	/// The identifier to remove on drop.
	pub(super) Identifier: u64,
}

#[path = "Lease/ImplDrop.rs"]
pub mod ImplDrop;

use std::sync::Arc;

use super::MultiplexerPending as Pending;
