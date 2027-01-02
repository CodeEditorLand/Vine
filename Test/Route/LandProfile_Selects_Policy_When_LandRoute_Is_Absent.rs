//! # Route::LandProfile_Selects_Policy_When_LandRoute_Is_Absent: profile fallback

#[test]
fn Fn() {
	let _Guard = ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

	Clear_Env();

	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::set_var(EnvProfile, "debug-remote");
	}

	assert_eq!(From_Env().Route, "Remote");

	assert_eq!(Policy_From_Env(), Remote_Policy);

	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::set_var(EnvProfile, "debug-server");
	}

	assert_eq!(Policy_From_Env(), Disabled_Policy);

	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::set_var(EnvProfile, "debug-mountain");
	}

	assert_eq!(Policy_From_Env(), Loopback_Policy);

	// LandRoute wins over LandProfile.
	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::set_var(EnvRoute, "Sidecar");
	}

	assert_eq!(From_Env().Route, "Sidecar");

	Clear_Env();
}

use Vine::Route::{
	Environment::Env::{EnvProfile::Const as EnvProfile, EnvRoute::Const as EnvRoute},
	Environment::EnvRead::From_Env::Fn as From_Env,
	Security::Policy::{
		DisabledPolicy::Const as Disabled_Policy,
		LoopbackPolicy::Const as Loopback_Policy,
		RemotePolicy::Const as Remote_Policy,
	},
	Security::PolicyResolve::Policy_From_Env::Fn as Policy_From_Env,
};

use super::{Clear_Env::Fn as Clear_Env, EnvLock::ENV_LOCK};
