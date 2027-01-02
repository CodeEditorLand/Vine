//! # Client::Connection::CheckSideCarHealth::State::Of: classify a connection
//!
//! ## Contract
//!
//! - `Fn(SideCarIdentifier) -> Result<Enum, VineError>`: returns `Absent` when
//!   no metadata entry exists, `Degraded` when `IsHealthy` is false or
//!   `FailureCount >= Client::State::Shared::Limits::Attempt::Const`, and `Ready` otherwise.
//!
//! ## Limits
//!
//! - Reads `Client::State::Shared::Registry::ConnectionMetadataMap::Const`
//!   only.

impl CheckSideCarHealthStateEnum {
	/// Classify a connection; returns `Ok(State::Absent)` when no metadata
	/// entry is registered.
	pub fn Of(
		SideCarIdentifier: &str,
	) -> Result<CheckSideCarHealthStateEnum, VineError> {
		match CONNECTION_METADATA.read(SideCarIdentifier, |_, Connection| {
			if !Connection.IsHealthy
				|| (Connection.FailureCount
					>= crate::Client::State::Shared::Limits::Attempt::Const)
			{
				CheckSideCarHealthStateEnum::Degraded
			} else {
				CheckSideCarHealthStateEnum::Ready
			}
		}) {
			Some(State) => Ok(State),

			None => Ok(CheckSideCarHealthStateEnum::Absent),
		}
	}
}

use super::CheckSideCarHealthStateEnum;
use crate::{
	Client::State::Shared::Registry::ConnectionMetadataMap::Const as CONNECTION_METADATA,
	Error::VineError::ErrorVineError as VineError,
};
