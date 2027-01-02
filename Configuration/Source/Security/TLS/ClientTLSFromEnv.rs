//! # Vine::Security::TLS::ClientTLSFromEnv: client TLS configuration
//!
//! ## Contract
//!
//! - `Fn() -> Result<Option<ClientTlsConfig>, VineError>`: builds the tonic
//!   client TLS configuration from the environment; returns `Ok(None)` when TLS
//!   is disabled.
//!
//! ## Limits
//!
//! - Uses the PEM CA at `Env::TLSCaEnv::Const` when set; otherwise relies on
//!   native trust roots.

/// Build the tonic client TLS configuration from the environment.
///
/// Returns `Ok(None)` when TLS is disabled. When enabled, uses the PEM CA at
/// `MOUNTAIN_TLS_CA` when set; otherwise relies on native trust roots.
pub fn Fn() -> Result<Option<tonic::transport::ClientTlsConfig>, VineError> {
	if !TLSEnabled::Fn() {
		return Ok(None);
	}

	let mut Config = tonic::transport::ClientTlsConfig::new();

	if let Some(CaPath) = Hosted::Environment::Read::String(TLSCaEnv::Const) {
		if !CaPath.trim().is_empty() {
			Config =
				Config.ca_certificate(tonic::transport::Certificate::from_pem(
					Hosted::File::Reads::Bytes::IO(std::path::Path::new(CaPath.trim())).map_err(|Error| {
						VineError::RPCError(format!(
							"failed to read TLS CA certificate {}: {}",
							CaPath, Error
						))
					})?,
				));
		} else {
			Config = Config.with_native_roots();
		}
	} else {
		Config = Config.with_native_roots();
	}

	Ok(Some(Config))
}

use super::{super::Env::TLSCaEnv, TLSEnabled};
use crate::Error::VineError::ErrorVineError as VineError;
