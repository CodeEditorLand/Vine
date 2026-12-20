//! # Vine::WaterService: generated Water gRPC bindings and empty server stub
//!
//! ## Contract
//!
//! - Includes `$OUT_DIR/vine.water.rs` - the prost/tonic output for
//!   `Configuration/Generated/Water.proto` (messages and the default-stub
//!   `ExtHostRpc` server trait) - under `WaterService::Generated`.
//! - Declares `WaterService` and implements the generated `ExtHostRpc` server
//!   trait with the generated default stubs (every method returns
//!   `Status::unimplemented`), so a server can bind without hand-written
//!   method bodies.
//! - `MUST NOT` be hand-edited into a real handler: overrides and manual
//!   impls replace the empty scaffold, not this module's include.
//!
//! ## Limits
//!
//! - Every `ExtHostRpc` method is the generated unimplemented default; no
//!   method dispatches to Water-generated handler rows yet.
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

/// Empty `ExtHostRPC` server: every generated method keeps its unimplemented
/// default stub.
#[derive(Clone, Copy, Debug, Default)]
pub struct WaterService;

#[tonic::async_trait]
impl Generated::ext_host_rpc_server::ExtHostRpc for WaterService {}
