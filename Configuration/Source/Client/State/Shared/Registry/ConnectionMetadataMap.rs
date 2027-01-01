//! # Client::State::Shared::Registry::ConnectionMetadataMap: the metadata map
//!
//! ## Contract
//!
//! - `Const`: the process-wide map of per-connection metadata keyed by sidecar
//!   identifier.
//!
//! ## Limits
//!
//! - Entries are removed only by `DisconnectFromSideCar` and eviction.

lazy_static! {

	/// Per-connection metadata keyed by sidecar identifier.
	///
	/// Tracks activity timestamps, failure counts, and health flags
	/// used by `CheckSideCarHealth` and the failure-eviction logic in
	/// `RecordSideCarFailure`.
	pub static ref Const:BBTreeMap<String, ConnectionMetadata::RegistryConnectionMetadata> =
		BBTreeMap::new();
}

use bbtree::BBTreeMap;

use lazy_static::lazy_static;

use super::ConnectionMetadata;
