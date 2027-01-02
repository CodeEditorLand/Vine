//! # Route::Default_Record_Is_Sidecar_Loopback: default route record and policy

#[test]
fn Fn() {
	let _Guard = ENV_LOCK.lock().unwrap_or_else(|Error| Error.into_inner());

	Clear_Env();

	let Record = From_Env();

	assert!(Record.Validate().is_ok());

	assert_eq!(Record.NoticeID, "Sidecar");

	assert_eq!(Record.Body.Route, "Sidecar");

	assert_eq!(Record.Body.Shell, "Tauri");

	assert_eq!(Record.Body.Workbench, "Static");

	assert_eq!(Record.Body.ExtensionHost, "CocoonNode");

	assert_eq!(Record.Body.Transport, "TauriIPC");

	assert_eq!(Record.Body.Compile, vec!["Static", "ExtensionHost"]);

	assert_eq!(Policy_From_Env(), Loopback_Policy);
}

use Vine::Route::{
	Environment::EnvRead::From_Env::Fn as From_Env,
	Security::Policy::{LoopbackPolicy::Const as Loopback_Policy, RoutePolicy as Policy},
	Security::PolicyResolve::Policy_From_Env::Fn as Policy_From_Env,
};

use super::{Clear_Env::Fn as Clear_Env, EnvLock::ENV_LOCK};
