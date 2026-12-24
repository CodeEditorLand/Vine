//! # Client::Connection::CheckSideCarHealth::State::Of: classify a connection
//!
//! ## Contract
//!
//! - `Fn(SideCarIdentifier) -> Result<Enum, VineError>`: returns `Absent` when
//!   no metadata entry exists, `Degraded` when `IsHealthy` is false or
//!   `FailureCount >= Attempt::Const`, and `Ready` otherwise.
//!
//! ## Limits
//!
//! - Reads `Client::State::Shared::Registry::ConnectionMetadataMap::Const`
//!   only.

use super::Enum;

use crate::Client::State::Shared::Registry::ConnectionMetadataMap::Const as CONNECTION_METADATA;

use crate::Error::VineError::Enum as VineError;

impl Enum {
	/// Classify a connection; returns `Ok(State::Absent)` when no metadata
	/// entry is registered.
	pub fn Of(SideCarIdentifier:&str) -> Result<Enum, VineError> {
		match CONNECTION_METADATA.read(SideCarIdentifier, |_, Connection| {
			if !Connection.IsHealthy
				|| (Connection.FailureCount
					>= crate::Client::State::Shared::Limits::Attempt::Const)
			{
				Enum::Degraded
			} else {
				Enum::Ready
			}
		}) {
			Some(State) => Ok(State),

			None => Ok(Enum::Absent),
		}
	}
}
