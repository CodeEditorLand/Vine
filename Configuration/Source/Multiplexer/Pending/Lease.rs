//! # Vine::Multiplexer::Pending::Lease: one live pending entry
//!
//! ## Contract
//!
//! - `Struct`: one live pending entry; dropping it removes the entry and frees
//!   its slot through `ImplDrop`.
//!
//! ## Limits
//!
//! - Holds the map and the identifier; no other state.

use std::sync::Arc;

use super::Struct as Pending;

/// One live pending entry. Dropping it removes the entry and frees its slot.
pub struct Struct {
	/// The map the entry was inserted into.
	Pending:Arc<Pending>,

	/// The identifier to remove on drop.
	Identifier:u64,
}

pub mod ImplDrop;
