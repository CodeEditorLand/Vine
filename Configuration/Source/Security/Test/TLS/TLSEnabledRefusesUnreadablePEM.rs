//! # Vine::Security::Test::TLS::TLSEnabledRefusesUnreadablePEM: enabling TLS with unreadable PEM paths refuses the server config with a path-naming error

/// Enabling TLS with unreadable PEM paths refuses the server config with a
/// path-naming error.
#[test]
fn Fn() {
	let _Guard =
		TLS_ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

	// SAFETY: serialized by TLS_ENV_LOCK; no other test reads these vars.
	unsafe {
		std::env::set_var(EnableTLSEnv, "1");

		std::env::set_var(TLSCertEnv, "/nonexistent/vine-cert.pem");

		std::env::set_var(TLSKeyEnv, "/nonexistent/vine-key.pem");

		std::env::remove_var(TLSCaEnv);
	}

	let Error = ServerTLSFromEnv().expect_err("unreadable cert refused");

	assert!(
		matches!(Error, VineError::RPCError(_)),
		"unexpected error: {Error}"
	);

	assert!(
		format!("{Error}").contains("/nonexistent/vine-cert.pem"),
		"{Error}"
	);

	// SAFETY: serialized by TLS_ENV_LOCK.
	unsafe {
		std::env::remove_var(EnableTLSEnv);

		std::env::remove_var(TLSCertEnv);

		std::env::remove_var(TLSKeyEnv);
	}
}

use super::super::super::Env::EnableTLSEnv::Const as EnableTLSEnv;

use super::super::super::Env::TLSCaEnv::Const as TLSCaEnv;

use super::super::super::Env::TLSCertEnv::Const as TLSCertEnv;

use super::super::super::Env::TLSKeyEnv::Const as TLSKeyEnv;

use super::super::super::TLS::ServerTLSFromEnv::Fn as ServerTLSFromEnv;

use super::super::Support::TLSEnvLock::TLS_ENV_LOCK;

use crate::Error::VineError::Enum as VineError;
