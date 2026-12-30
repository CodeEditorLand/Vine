//! # Vine::Security::Test::TLS::TLSDisabledByDefault: TLS is off by default and both config builders return `Ok(None)`

/// TLS is off by default and both config builders return `Ok(None)`.
#[test]
fn Fn() {

	let _Guard = TLS_ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

	// SAFETY: serialized by TLS_ENV_LOCK; no other test reads these vars.
	unsafe {
		std::env::remove_var(EnableTLSEnv);

		std::env::remove_var(TLSCertEnv);

		std::env::remove_var(TLSKeyEnv);

		std::env::remove_var(TLSCaEnv);
	}

	assert!(!TLSEnabled());

	assert!(ServerTLSFromEnv().expect("server tls disabled").is_none());

	assert!(ClientTLSFromEnv().expect("client tls disabled").is_none());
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
	},
	Support::TLSEnvLock::TLS_ENV_LOCK,
};
