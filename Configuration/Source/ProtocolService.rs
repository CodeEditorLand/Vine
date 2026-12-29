//! # Vine::ProtocolService: generated protocol gRPC bindings and handler-row dispatch
//!
//! ## Contract
//!
//! - Includes `$OUT_DIR/vine.protocol.rs` - the prost/tonic output for the
//!   Maintain Codegen Protocol file `Configuration/Generated/Protocol.proto`
//!   (messages and the required-method `ExtHostRPC` server trait; no default
//!   bodies) - under `ProtocolService::Generated`.
//! - `Outcome::Fn(Provider, Surface) -> String`: the provider-model outcome
//!   shared with `Parity::Parity::Replay::Replay_One::Fn`: `""` for `Discard`,
//!   `Relay:<Surface>` for `Relay`, `Native:<Surface>` for `Native`,
//!   `Passthrough:<Surface>` otherwise.
//! - `Route(Surface, Request) -> Result<Response<RPCResponse>, Status>`:
//!   resolves the exact `ExtHostRPC/<Shape>` surface through the generated
//!   `ProtocolGenerated::RPC::Find` handler rows, returns `Status::not_found` for
//!   an unknown surface and `Status::invalid_argument` naming
//!   `Surface_Mismatch:<Method>:<Claimed>` when the request's own non-empty
//!   `surface` field disagrees with the method's surface, and otherwise answers
//!   with `Outcome::Fn(Row.Provider, Surface)` in `RPCResponse.error`
//!   (`payload` empty); the method name owns the surface.
//! - Includes `$OUT_DIR/vine.protocol.service.rs`, derived by the build script
//!   from the generated trait: one `ExtHostRPC` method per generated rpc, keyed
//!   by the exact `ExtHostRPC/<Shape>` doc line, each calling `Route`.
//! - `MUST NOT` be hand-edited into a real handler: overrides and manual impls
//!   replace the generated dispatch, not this module's includes.
//!
//! ## Limits
//!
//! - `Passthrough`, `Relay` and `Native` rows answer with their provider error
//!   text; no row has a concrete implementation in this tree yet (precedence
//!   manual -> Override -> Generated -> wildcard relay is not wired; overrides
//!   live in the Mountain Override tree).
//! - Compiled only with the `Protocol_Generated` feature and requires the
//!   Maintain-generated `Configuration/Generated/Protocol.proto` to exist before
//!   the build.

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

/// `ExtHostRPC` server dispatching every generated method to its handler row.
///
/// The type name stays `ProtocolService` because the generated
/// `vine.protocol.service.rs` include names it; its method lives in `Route`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ProtocolService;

pub mod Generated;

pub mod Outcome;

pub mod Route;

include!(concat!(env!("OUT_DIR"), "/vine.protocol.service.rs"));
