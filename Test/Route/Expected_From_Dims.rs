//! # Route::Expected_From_Dims: the policy generated route dimensions resolve to

/// The policy the generated route dimensions resolve to in Vine.
pub(super) fn Fn(Workbench: &str, ExtensionHost: &str) -> Policy {
	if Workbench == "Server"
		|| matches!(
			ExtensionHost,
			"None" | "WebWorker" | "ExtensionHostWorker" | "GroveWASM"
		) {
		return Disabled_Policy;
	}

	if Workbench == "RemoteWeb" {
		return Remote_Policy;
	}

	Loopback_Policy
}

use Vine::Route::Security::Policy::{
	DisabledPolicy::Const as Disabled_Policy,
	LoopbackPolicy::Const as Loopback_Policy,
	RemotePolicy::Const as Remote_Policy,
	RoutePolicy as Policy,
};
