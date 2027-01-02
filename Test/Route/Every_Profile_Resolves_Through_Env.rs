//! # Route::Every_Profile_Resolves_Through_Env: every profile resolves via LandProfile

#[test]
fn Fn() {
	let _Guard = ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

	Clear_Env();

	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::remove_var(EnvRoute);
	}

	for (Profile, Preset) in PROFILES {
		// SAFETY: serialized by ENV_LOCK.
		unsafe {
			std::env::set_var(EnvProfile, Profile);
		}

		assert_eq!(From_Env().Route, *Preset, "profile {Profile} route");

		assert_eq!(
			Policy_From_Env(),
			Profile_Policy(Profile).expect("profile policy"),
			"profile {Profile} policy"
		);
	}

	Clear_Env();
}

use Vine::Route::{
	Environment::Env::{EnvProfile::Const as EnvProfile, EnvRoute::Const as EnvRoute},
	Environment::EnvRead::From_Env::Fn as From_Env,
	Security::PolicyResolve::{
		Policy_From_Env::Fn as Policy_From_Env,
		Profile_Policy::Fn as Profile_Policy,
	},
	Environment::Table::Profiles::Const as PROFILES,
};

use super::{Clear_Env::Fn as Clear_Env, EnvLock::ENV_LOCK};
