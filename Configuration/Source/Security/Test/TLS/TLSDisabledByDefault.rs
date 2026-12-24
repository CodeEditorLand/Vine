//! # Vine::Security::Test::TLS::TLSDisabledByDefault: TLS is off by default and both config builders return `Ok(None)`

use super::super::super::Env::EnableTLSEnv::Const as EnableTLSEnv;

use super::super::super::Env::TLSCaEnv::Const as TLSCaEnv;

use super::super::super::Env::TLSCertEnv::Const as TLSCertEnv;

use super::super::super::Env::TLSKeyEnv::Const as TLSKeyEnv;

use super::super::super::TLS::ClientTLSFromEnv::Fn as ClientTLSFromEnv;

use super::super::super::TLS::ServerTLSFromEnv::Fn as ServerTLSFromEnv;

use super::super::super::TLS::TLSEnabled::Fn as TLSEnabled;

use super::super::Support::TLSEnvLock::TLS_ENV_LOCK;

/// TLS is off by default and both config builders return `Ok(None)`.
#[test]
fn Fn() {
	let _Guard =
		TLS_ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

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
