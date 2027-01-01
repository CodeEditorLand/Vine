//! # Vine::Security::Test::TLS::TLSEnabledRequiresCertAndKey: enabling TLS without cert/key refuses the server config; the client config is built

/// Enabling TLS without `MOUNTAIN_TLS_CERT` / `MOUNTAIN_TLS_KEY` refuses
/// the server config; the client config is built (native roots or CA).
#[test]
fn Fn() {

	let _Guard = TLS_ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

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

use super::super::{
	super::{
		Env::{
			EnableTLSEnv::Const as EnableTLSEnv,
			TLSCaEnv::Const as TLSCaEnv,
			TLSCertEnv::Const as TLSCertEnv,
			TLSKeyEnv::Const as TLSKeyEnv,
		},
		TLS::{
			ClientTLSFromEnv::Fn as ClientTLSFromEnv,
			ServerTLSFromEnv::Fn as ServerTLSFromEnv,
			TLSEnabled::Fn as TLSEnabled,
		},
		Token::SessionToken::Fn as SessionToken,
	},
	Support::TLSEnvLock::TLS_ENV_LOCK,
};

use crate::Error::VineError::ErrorVineError as VineError;
