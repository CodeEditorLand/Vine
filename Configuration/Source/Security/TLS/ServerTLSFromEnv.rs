//! # Vine::Security::TLS::ServerTLSFromEnv: server TLS configuration
//!
//! ## Contract
//!
//! - `Fn() -> Result<Option<ServerTlsConfig>, VineError>`: builds the tonic
//!   server TLS configuration from the environment; returns `Ok(None)` when TLS
//!   is disabled.
//!
//! ## Limits
//!
//! - Reads PEM files from `Env::TLSCertEnv::Const` and `Env::TLSKeyEnv::Const`;
//!   does not generate or rotate certificates.

/// Build the tonic server TLS configuration from the environment.
///
/// Returns `Ok(None)` when TLS is disabled. When enabled, both
/// `MOUNTAIN_TLS_CERT` and `MOUNTAIN_TLS_KEY` must name readable PEM files.
pub fn Fn() -> Result<Option<tonic::transport::ServerTlsConfig>, VineError> {
	if !TLSEnabled::Fn() {
		return Ok(None);
	}

	let CertPath = Hosted::Environment::Read::String(TLSCertEnv::Const)
		.ok_or_else(|| {
			VineError::RPCError(format!(
				"{} is enabled but {} is not set",
				EnableTLSEnv::Const,
				TLSCertEnv::Const
			))
		})?;

	let KeyPath = Hosted::Environment::Read::String(TLSKeyEnv::Const)
		.ok_or_else(|| {
			VineError::RPCError(format!(
				"{} is enabled but {} is not set",
				EnableTLSEnv::Const,
				TLSKeyEnv::Const
			))
		})?;

	let Cert = Hosted::File::Reads::Bytes::IO(std::path::Path::new(&CertPath)).map_err(|Error| {
		VineError::RPCError(format!(
			"failed to read TLS certificate {}: {}",
			CertPath, Error
		))
	})?;

	let Key = Hosted::File::Reads::Bytes::IO(std::path::Path::new(&KeyPath)).map_err(|Error| {
		VineError::RPCError(format!(
			"failed to read TLS private key {}: {}",
			KeyPath, Error
		))
	})?;

	Ok(Some(
		tonic::transport::ServerTlsConfig::new()
			.identity(tonic::transport::Identity::from_pem(Cert, Key)),
	))
}

use super::{
	super::Env::{EnableTLSEnv, TLSCertEnv, TLSKeyEnv},
	TLSEnabled,
};
use crate::Error::VineError::ErrorVineError as VineError;
