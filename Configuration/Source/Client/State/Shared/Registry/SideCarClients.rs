//! # Client::State::Shared::Registry::SideCarClients: the connection pool
//!
//! ## Contract
//!
//! - `Const`: the process-wide connection pool mapping sidecar identifiers to
//!   their gRPC clients.
//!
//! ## Limits
//!
//! - Entries are removed only by `DisconnectFromSideCar` and eviction.

lazy_static! {

	/// Connection pool mapping sidecar identifiers to their gRPC clients.
	///
	/// Populated by `ConnectToSideCar` on success; consumed by
	/// `SendRequest`, `SendNotification`, and `DisconnectFromSideCar`.
	/// Concurrent `BBTreeMap` so parallel LSP `SendRequest` lookups do
	/// not serialize on a single global lock.
	pub static ref Const:BBTreeMap<String, CocoonClient::ContractCocoonClient> =
		BBTreeMap::new();
}

use bbtree::BBTreeMap;

use lazy_static::lazy_static;

use super::super::Contract::CocoonClient;
