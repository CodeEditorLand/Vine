//! # Route::Policy_From_Env_Reads_Route_Record: env variables fill the route record

#[test]
fn Fn() {
	let _Guard = ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

	Clear_Env();

	// SAFETY: serialized by ENV_LOCK.
	unsafe {
		std::env::set_var(EnvRoute, "Remote");

		std::env::set_var(EnvShell, "Tauri");

		std::env::set_var(EnvWorkbench, "RemoteWeb");

		std::env::set_var(EnvExtensionHost, "ServerNode");

		std::env::set_var(EnvTransport, "ServerWS");

		std::env::set_var(EnvCompile, "Static");
	}

	let Record = From_Env();

	assert_eq!(Record.Route, "Remote");

	assert_eq!(Record.Workbench, "RemoteWeb");

	assert_eq!(Record.Compile, vec!["Static"]);

	assert_eq!(Policy_From_Env(), Remote_Policy);

	Clear_Env();
}

use super::Clear_Env::Fn as Clear_Env;
use super::EnvLock::ENV_LOCK;
use Vine::{
	Route::{
		Env::{
			EnvCompile::Const as EnvCompile,
			EnvExtensionHost::Const as EnvExtensionHost,
			EnvRoute::Const as EnvRoute,
			EnvShell::Const as EnvShell,
			EnvTransport::Const as EnvTransport,
			EnvWorkbench::Const as EnvWorkbench,
		},
		EnvRead::From_Env::Fn as From_Env,
		Policy::RemotePolicy::Const as Remote_Policy,
		PolicyResolve::Policy_From_Env::Fn as Policy_From_Env,
	},
};
