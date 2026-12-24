//! # Vine::Route::PolicyResolve::Policy_Of: policy for one route record
//!
//! ## Contract
//!
//! - `Fn(Record::Struct) -> Policy::Struct`: the named `Route` row first, else
//!   dimension inference.
//!
//! ## Limits
//!
//! - Infers from the record dimensions only; does not read the environment.

/// Resolves the Vine policy for one route record.
pub fn Fn(Record:&Record::Struct) -> Policy::Struct {
	if let Some((_, Policy)) =
		Routes::Const.iter().find(|(Name, _)| *Name == Record.Route.as_str())
	{
		return *Policy;
	}

	if Record.Workbench == "Server"
		|| matches!(
			Record.ExtensionHost.as_str(),
			"None" | "WebWorker" | "ExtensionHostWorker" | "GroveWASM"
		) {
		return Policy::DisabledPolicy::Const;
	}

	if Record.Workbench == "RemoteWeb" {
		return Policy::RemotePolicy::Const;
	}

	if Record.Transport == "Bridge" {
		return Policy::BridgePolicy::Const;
	}

	Policy::LoopbackPolicy::Const
}

use super::super::Policy;

use super::super::super::Environment::Record;

use super::super::super::Environment::Table::Routes;
