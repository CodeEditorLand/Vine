//! # Route::Default_Record_Is_Sidecar_Loopback: default route record and policy

use super::Clear_Env::Fn as Clear_Env;
use super::EnvLock::ENV_LOCK;
use Vine::{
	Route::{
		EnvRead::From_Env::Fn as From_Env,
		Policy::{
			LoopbackPolicy::Const as Loopback_Policy,
			Struct as Policy,
		},
		PolicyResolve::Policy_From_Env::Fn as Policy_From_Env,
	},
};

#[test]
fn Fn() {
	let _Guard = ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

	Clear_Env();

	let Record = From_Env();

	assert_eq!(Record.Route, "Sidecar");

	assert_eq!(Record.Shell, "Tauri");

	assert_eq!(Record.Workbench, "Static");

	assert_eq!(Record.ExtensionHost, "CocoonNode");

	assert_eq!(Record.Transport, "TauriIPC");

	assert_eq!(Record.Compile, vec!["Static", "ExtensionHost"]);

	assert_eq!(Policy_From_Env(), Loopback_Policy);
}
