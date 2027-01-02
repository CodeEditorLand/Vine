//! # Route::Clear_Env: removes every route and TLS env variable

/// Removes every route and TLS env variable the tests set.
pub(super) fn Fn() {
	for Name in {
		let Eliminated: [&str; 8] = [
			EnvRoute,
			EnvProfile,
			EnvShell,
			EnvWorkbench,
			EnvExtensionHost,
			EnvTransport,
			EnvCompile,
			EnableTLSEnv,
		];

		Eliminated
	} {
		// SAFETY: every env test holds ENV_LOCK.
		unsafe {
			std::env::remove_var(Name);
		}
	}
}

use Vine::{
	Route::Environment::Env::{
		EnvCompile::Const as EnvCompile,
		EnvExtensionHost::Const as EnvExtensionHost,
		EnvProfile::Const as EnvProfile,
		EnvRoute::Const as EnvRoute,
		EnvShell::Const as EnvShell,
		EnvTransport::Const as EnvTransport,
		EnvWorkbench::Const as EnvWorkbench,
	},
	Security::Env::EnableTLSEnv::Const as EnableTLSEnv,
};
