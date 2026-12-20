//! # Vine::WaterService: generated Water gRPC bindings and handler-row dispatch
//!
//! ## Contract
//!
//! - Includes `$OUT_DIR/vine.water.rs` - the prost/tonic output for
//!   `Configuration/Generated/Water.proto` (messages and the required-method
//!   `ExtHostRpc` server trait; no default bodies) - under
//!   `WaterService::Generated`.
//! - `Outcome(Provider, Surface) -> String`: the provider-model outcome shared
//!   with `Parity::Replay::Replay_One`: `""` for `Discard`, `Relay:<Surface>`
//!   for `Relay`, `Native:<Surface>` for `Native`, `Passthrough:<Surface>`
//!   otherwise.
//! - `Route(Surface, Request) -> Result<Response<RpcResponse>, Status>`:
//!   resolves the exact `ExtHostRPC/<Shape>` surface through the generated
//!   `WaterGenerated::RPC::Find` handler rows, returns `Status::not_found` for
//!   an unknown surface and `Status::invalid_argument` naming
//!   `Surface_Mismatch:<Method>:<Claimed>` when the request's own non-empty
//!   `surface` field disagrees with the method's surface, and otherwise answers
//!   with `Outcome(Row.Provider, Surface)` in `RpcResponse.error` (`payload`
//!   empty); the method name owns the surface.
//! - Includes `$OUT_DIR/vine.water.service.rs`, derived by the build script
//!   from the generated trait: one `ExtHostRpc` method per generated rpc, keyed
//!   by the exact `ExtHostRPC/<Shape>` doc line, each calling `Route`.
//! - `MUST NOT` be hand-edited into a real handler: overrides and manual impls
//!   replace the generated dispatch, not this module's includes.
//!
//! ## Limits
//!
//! - `Passthrough`, `Relay` and `Native` rows answer with their provider error
//!   text; no row has a concrete implementation in this tree yet (precedence
//!   manual → Override → Generated → wildcard relay is not wired; overrides
//!   live in the Mountain Override tree).
//! - Compiled only with the `Water_Generated` feature and requires
//!   `Configuration/Generated/Water.proto` to exist before the build.

#![allow(
	clippy::all,
	unused_imports,
	unknown_lints,
	non_shorthand_field_patterns,
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_variables,
	unused_assignments
)]

/// Generated prost/tonic bindings for `Configuration/Generated/Water.proto`.
pub mod Generated {
	#![allow(
		clippy::all,
		unused_imports,
		unknown_lints,
		non_shorthand_field_patterns,
		non_snake_case,
		non_camel_case_types,
		non_upper_case_globals,
		dead_code,
		unused_variables,
		unused_assignments
	)]

	include!(concat!(env!("OUT_DIR"), "/vine.water.rs"));
}

/// `ExtHostRPC` server dispatching every generated method to its handler row.
#[derive(Clone, Copy, Debug, Default)]
pub struct WaterService;

/// Provider-model outcome for one surface, matching the replay model.
pub fn Outcome(Provider:&str, Surface:&str) -> String {
	match Provider {
		"Discard" => String::new(),

		"Relay" => format!("Relay:{}", Surface),

		"Native" => format!("Native:{}", Surface),

		_ => format!("Passthrough:{}", Surface),
	}
}

impl WaterService {
	/// Route one call to the generated handler row for its exact surface.
	///
	/// # Errors
	///
	/// Returns `Status::not_found` when the surface has no generated row, and
	/// `Status::invalid_argument` when the request claims a different non-empty
	/// `surface`.
	pub async fn Route(
		Surface:&str,

		Request:tonic::Request<Generated::RpcRequest>,
	) -> Result<tonic::Response<Generated::RpcResponse>, tonic::Status> {
		let Claimed = Request.get_ref().surface.as_str();

		if !Claimed.is_empty() && Claimed != Surface {
			return Err(tonic::Status::invalid_argument(format!(
				"Surface_Mismatch:{}:{}",
				Surface, Claimed
			)));
		}

		let Some(Row) = crate::WaterGenerated::RPC::Find(Surface) else {
			return Err(tonic::Status::not_found(format!(
				"Unknown_Surface:{}",
				Surface
			)));
		};

		Ok(tonic::Response::new(Generated::RpcResponse {
			payload:String::new(),

			error:Outcome(Row.Provider, Surface),
		}))
	}
}

include!(concat!(env!("OUT_DIR"), "/vine.water.service.rs"));
