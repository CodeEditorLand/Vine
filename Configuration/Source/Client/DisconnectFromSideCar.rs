//! # Client::DisconnectFromSideCar: disconnect from a sidecar
//!
//! ## What this is
//!
//! Removes a sidecar from both the connection pool and the metadata tracker
//! and, under the `multiplexer` feature, closes its streaming multiplexer by
//! instance so a newer generation's stream is not disturbed.
//!
//! ## What it refuses
//!
//! - An unknown sidecar: returns `VineError::ClientNotConnected` when no pool
//!   entry was removed.

use crate::{
	Client::Shared::{CONNECTION_METADATA, SIDECAR_CLIENTS},
	Error::VineError,
	dev_log,
};

/// Disconnect from a sidecar process. Removes the entry from both the
/// connection pool and the metadata tracker, and closes any streaming
/// multiplexer that belongs to it.
///
/// The multiplexer is closed by instance, so a stream that a newer generation
/// already replaced is not disturbed.
pub fn Fn(SideCarIdentifier:String) -> Result<(), VineError> {

	let Removed = SIDECAR_CLIENTS.remove(&SideCarIdentifier).is_some();

	CONNECTION_METADATA.remove(&SideCarIdentifier);

	#[cfg(feature = "multiplexer")]
	match crate::Multiplexer::Multiplexer::Lookup(&SideCarIdentifier) {
		Some(Multiplexer) => {
			Multiplexer.Close();
		},

		None => {},
	}

	if Removed {
		dev_log!(
			"grpc",

			"[VineClient] Disconnected from sidecar '{}'",

			SideCarIdentifier
		);

		Ok(())
	} else {
		Err(VineError::ClientNotConnected(SideCarIdentifier))
	}
}
