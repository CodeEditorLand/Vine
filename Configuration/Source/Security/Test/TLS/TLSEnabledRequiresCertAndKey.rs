//! # Vine::Security::Test::TLS::TLSEnabledRequiresCertAndKey: enabling TLS without cert/key refuses the server config; the client config is built

use super::super::super::Env::EnableTLSEnv::Const as EnableTLSEnv;

use super::super::super::Env::TLSCaEnv::Const as TLSCaEnv;

use super::super::super::Env::TLSCertEnv::Const as TLSCertEnv;

use super::super::super::Env::TLSKeyEnv::Const as TLSKeyEnv;

use super::super::super::TLS::ClientTLSFromEnv::Fn as ClientTLSFromEnv;

use super::super::super::TLS::ServerTLSFromEnv::Fn as ServerTLSFromEnv;

use super::super::super::TLS::TLSEnabled::Fn as TLSEnabled;

use super::super::super::Token::SessionToken::Fn as SessionToken;

use super::super::Support::TLSEnvLock::TLS_ENV_LOCK;

use crate::Error::VineError::Enum as VineError;

/// Enabling TLS without `MOUNTAIN_TLS_CERT` / `MOUNTAIN_TLS_KEY` refuses
/// the server config; the client config is built (native roots or CA).
#[test]
fn Fn() {
	let _Guard =
		TLS_ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

	// SAFETY: serialized by TLS_ENV_LOCK; no other test reads these vars.
	unsafe {
		std::env::set_var(EnableTLSEnv, "true");

		std::env::remove_var(TLSCertEnv);

		std::env::remove_var(TLSKeyEnv);

		std::env::remove_var(TLSCaEnv);
	}

	assert!(TLSEnabled());

	let Error = ServerTLSFromEnv().expect_err("missing cert/key refused");

	assert!(
		matches!(Error, VineError::RPCError(_)),
		"unexpected error: {Error}"
	);

	assert!(
		!format!("{Error}").contains(SessionToken()),
		"error must not leak the session token"
	);

	assert!(ClientTLSFromEnv().expect("client tls").is_some());

	// SAFETY: serialized by TLS_ENV_LOCK.
	unsafe {
		std::env::remove_var(EnableTLSEnv);
	}
}
