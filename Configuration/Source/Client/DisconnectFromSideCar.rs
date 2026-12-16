//! Disconnect from a sidecar process. Removes the entry from both the
//! connection pool and the metadata tracker.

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

	CONNECTION_METADATA.lock().remove(&SideCarIdentifier);

	#[cfg(feature = "multiplexer")]
	if let Some(Multiplexer) =
		crate::Multiplexer::Multiplexer::Lookup(&SideCarIdentifier)
	{
		Multiplexer.Close();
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
