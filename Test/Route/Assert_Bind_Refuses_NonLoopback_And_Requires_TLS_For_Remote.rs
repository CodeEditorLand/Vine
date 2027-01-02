//! # Route::Assert_Bind_Refuses_NonLoopback_And_Requires_TLS_For_Remote: bind guard

#[test]
fn Fn() {
	let _Guard = ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

	Clear_Env();

	assert!(
		Assert_Bind(
			"127.0.0.1:50051".parse().unwrap(),
			"Test",
			&Loopback_Policy
		)
		.is_ok()
	);

	let Error =
		Assert_Bind("0.0.0.0:50051".parse().unwrap(), "Test", &Loopback_Policy)
			.expect_err("non-loopback refused on loopback policy");

	assert!(format!("{Error}").contains("loopback"), "{Error}");

	// Remote policy without TLS refuses even a loopback bind.
	assert!(Require_TLS(&Remote_Policy).is_err());

	let Error =
		Assert_Bind("10.0.0.5:50051".parse().unwrap(), "Test", &Remote_Policy)
			.expect_err("remote requires TLS");

	assert!(
		format!("{Error}").contains(EnableTLSEnv),
		"error names the TLS env: {Error}"
	);

	// SAFETY: serialized by ENV_LOCK; no other test reads EnableTLSEnv here.
	unsafe {
		std::env::set_var(EnableTLSEnv, "1");
	}

	assert!(Require_TLS(&Remote_Policy).is_ok());

	assert!(
		Assert_Bind("10.0.0.5:50051".parse().unwrap(), "Test", &Remote_Policy)
			.is_ok()
	);

	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::remove_var(EnableTLSEnv);
	}
}

use Vine::{
	Route::{
		Security::Guard::{
			Assert_Bind::Fn as Assert_Bind,
			Require_TLS::Fn as Require_TLS,
		},
		Security::Policy::{
			LoopbackPolicy::Const as Loopback_Policy,
			RemotePolicy::Const as Remote_Policy,
		},
	},
	Security::Env::EnableTLSEnv::Const as EnableTLSEnv,
};

use super::{Clear_Env::Fn as Clear_Env, EnvLock::ENV_LOCK};
