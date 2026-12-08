//! Health check: connection exists in the pool, last activity within
//! `crate::Client::Shared::Interval::Const`, and failure count below the retry
//! threshold.

use std::time::Duration;

use crate::{
	Client::Shared::{
		CONNECTION_METADATA,
	},
	Error::VineError,
};

/// Health check: connection exists in the pool, last activity within
/// `crate::Client::Shared::Interval::Const`, and failure count below th
pub fn Fn(SideCarIdentifier:&str) -> Result<bool, VineError> {
	let Metadata = CONNECTION_METADATA.lock();

	match Metadata.get(SideCarIdentifier) {
		Some(Connection) => {
			let IsStale = Connection.LastActivity.elapsed()
				> Duration::from_millis(crate::Client::Shared::Interval::Const);

			let HasManyFailures = Connection.FailureCount > crate::Client::Shared::Attempts::Const;

			Ok(Connection.IsHealthy && !IsStale && !HasManyFailures)
		},

		None => {
			Err(VineError::ClientNotConnected(SideCarIdentifier.to_string()))
		},
	}
}
