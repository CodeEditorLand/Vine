//! # Vine::Route::Environment::EnvRead::From_Env: route record from environment
//!
//! ## Contract
//!
//! - `Fn() -> Record::RouteRecordRow`: reads the route record from the
//!   environment with the Sidecar defaults.
//!
//! ## Limits
//!
//! - Reads the environment only; it does not resolve the policy.

/// Reads the route record from the environment with the Sidecar defaults.
pub fn Fn() -> RecordRow {
	let Compile = Env_Value::Fn(Env::EnvCompile::Const, "Static,ExtensionHost");

	let Body = RouteRecordBody {
		Route: match Hosted::Environment::Read::String(Env::EnvRoute::Const) {
			Some(Value) if !Value.trim().is_empty() => Value.trim().to_string(),

			_ => {
				match Hosted::Environment::Read::String(Env::EnvProfile::Const)
				{
					Some(Profile) if !Profile.trim().is_empty() => {
						let Profile = Profile.trim();

						Preset_Of_Profile::Fn(Profile)
							.unwrap_or(Profile)
							.to_string()
					},

					_ => Env::DefaultRoute::Const.to_string(),
				}
			},
		},

		Shell: Env_Value::Fn(Env::EnvShell::Const, "Tauri"),

		Workbench: Env_Value::Fn(Env::EnvWorkbench::Const, "Static"),

		ExtensionHost: Env_Value::Fn(
			Env::EnvExtensionHost::Const,
			"CocoonNode",
		),

		Transport: Env_Value::Fn(Env::EnvTransport::Const, "TauriIPC"),

		Compile: Compile
			.split(',')
			.map(str::trim)
			.filter(|Each| !Each.is_empty())
			.map(str::to_string)
			.collect(),
	};

	RecordRow::From_Body(Body.Route.clone(), Body)
}

use super::{
	super::{
		Env,
		Record::{
			RouteRecordBody,
			RouteRecordRow as RecordRow,
			RouteRecordRow,
		},
	},
	Env_Value,
	Preset_Of_Profile,
};
