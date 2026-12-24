//! # Vine::Security::Test::TLS::ClientTLSRefusesUnreadableCA: enabling TLS with an unreadable CA refuses the client config with a path-naming error

/// Enabling TLS with an unreadable `MOUNTAIN_TLS_CA` refuses the client
/// config with a path-naming error.
#[test]
fn Fn() {
	let _Guard =
		TLS_ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

	// SAFETY: serialized by TLS_ENV_LOCK; no other test reads these vars.
	unsafe {
		std::env::set_var(EnableTLSEnv, "1");

		std::env::set_var(TLSCaEnv, "/nonexistent/vine-ca.pem");
	}

	let Error = ClientTLSFromEnv().expect_err("unreadable CA refused");

	assert!(
		matches!(Error, VineError::RPCError(_)),
		"unexpected error: {Error}"
	);

	assert!(
		format!("{Error}").contains("/nonexistent/vine-ca.pem"),
		"{Error}"
	);

	assert!(
		!format!("{Error}").contains(SessionToken()),
		"error must not leak the session token"
	);

	// SAFETY: serialized by TLS_ENV_LOCK.
	unsafe {
		std::env::remove_var(EnableTLSEnv);

		std::env::remove_var(TLSCaEnv);
	}
}

use super::super::super::Env::EnableTLSEnv::Const as EnableTLSEnv;

use super::super::super::Env::TLSCaEnv::Const as TLSCaEnv;

use super::super::super::TLS::ClientTLSFromEnv::Fn as ClientTLSFromEnv;

use super::super::super::Token::SessionToken::Fn as SessionToken;

use super::super::Support::TLSEnvLock::TLS_ENV_LOCK;

use crate::Error::VineError::Enum as VineError;
