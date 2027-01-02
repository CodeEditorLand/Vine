//! # Client::State::Shared::Operations::ConnectionGeneration: owning generation
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>) -> Option<u64>`: the generation currently owning
//!   `SideCarIdentifier`, if any.
//!
//! ## Limits
//!
//! - Reads `Client::State::Shared::Registry::ConnectionMetadataMap::Const` only.

/// The generation currently owning `SideCarIdentifier`, if any.
pub fn Fn(SideCarIdentifier: &str) -> Option<u64> {
	CONNECTION_METADATA
		.read(SideCarIdentifier, |_, Metadata| Metadata.Generation)
}

use crate::Client::State::Shared::Registry::ConnectionMetadataMap::Const as CONNECTION_METADATA;
