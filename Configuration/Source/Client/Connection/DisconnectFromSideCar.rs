//! # Client::Connection::DisconnectFromSideCar: disconnect from a sidecar
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>) -> Result<(), VineError>`: removes the identifier
//!   from `SIDECAR_CLIENTS` and `CONNECTION_METADATA`, and under the
//!   `multiplexer` feature closes the multiplexer registered for it by
//!   instance.
//! - Refuses an identifier with no pool entry with
//!   `VineError::ClientNotConnected` (`Result`, `Removed` flag).
//!
//! ## Limits
//!
//! - Does not await or drain in-flight requests on the closed multiplexer, and
//!   removes the metadata entry even when the pool entry was absent.

/// Disconnect from a sidecar process. Removes the entry from both the
/// connection pool and the metadata tracker, and closes any streaming
/// multiplexer that belongs to it.
///
/// The multiplexer is closed by instance, so a stream that a newer generation
/// already replaced is not disturbed.
pub fn Fn(SideCarIdentifier: String) -> Result<(), VineError> {
	let Removed = SIDECAR_CLIENTS.remove(&SideCarIdentifier).is_some();

	CONNECTION_METADATA.remove(&SideCarIdentifier);

	#[cfg(feature = "multiplexer")]
	match crate::Multiplexer::Core::Multiplexer::MultiplexerMultiplexer::Lookup(
		&SideCarIdentifier,
	) {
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

use crate::{
	Client::State::Shared::Registry::{
		ConnectionMetadataMap::Const as CONNECTION_METADATA,
		SideCarClients::Const as SIDECAR_CLIENTS,
	},
	Error::VineError::ErrorVineError as VineError,
	dev_log,
};
