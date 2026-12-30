//! # Vine::Route::EnvRead::From_Env: route record from environment
//!
//! ## Contract
//!
//! - `Fn() -> Record::Struct`: reads the route record from the environment with
//!   the Sidecar defaults.
//!
//! ## Limits
//!
//! - Reads the environment only; it does not resolve the policy.

/// Reads the route record from the environment with the Sidecar defaults.
pub fn Fn() -> Struct {

	let Compile = Env_Value::Fn(Env::EnvCompile::Const, "Static,ExtensionHost");

	Struct {
		Route:match Hosted::Environment::Read::String(Env::EnvRoute::Const) {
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

		Shell:Env_Value::Fn(Env::EnvShell::Const, "Tauri"),

		Workbench:Env_Value::Fn(Env::EnvWorkbench::Const, "Static"),

		ExtensionHost:Env_Value::Fn(Env::EnvExtensionHost::Const, "CocoonNode"),

		Transport:Env_Value::Fn(Env::EnvTransport::Const, "TauriIPC"),

		Compile:Compile
			.split(',')
			.map(str::trim)
			.filter(|Each| !Each.is_empty())
			.map(str::to_string)
			.collect(),
	}
}

use super::{
	super::{Env, Record::Struct},
	Env_Value,
	Preset_Of_Profile,
};
