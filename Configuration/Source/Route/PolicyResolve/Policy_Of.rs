//! # Vine::Route::Security::PolicyResolve::Policy_Of: policy for one route record
//!
//! ## Contract
//!
//! - `Fn(Route::Environment::Record::RouteRecordRow) -> Policy::RoutePolicy`: the named `Route` row
//!   first, else dimension inference.
//!
//! ## Limits
//!
//! - Infers from the record dimensions only; does not read the environment.

/// Resolves the Vine policy for one route record.
pub fn Fn(Record: &Record::RouteRecordRow) -> Policy::RoutePolicy {
	if let Some((_, Policy)) = Routes::Const
		.iter()
		.find(|(Name, _)| *Name == Record.Body.Route.as_str())
	{
		return *Policy;
	}

	if Record.Body.Workbench == "Server"
		|| matches!(
			Record.Body.ExtensionHost.as_str(),
			"None" | "WebWorker" | "ExtensionHostWorker" | "GroveWASM"
		) {
		return Policy::DisabledPolicy::Const;
	}

	if Record.Body.Workbench == "RemoteWeb" {
		return Policy::RemotePolicy::Const;
	}

	if Record.Body.Transport == "Bridge" {
		return Policy::BridgePolicy::Const;
	}

	Policy::LoopbackPolicy::Const
}

use super::super::{
	super::Environment::{Record, Table::Routes},
	Policy,
};
