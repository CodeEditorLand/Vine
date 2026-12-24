//! # Vine::Route::Policy: resolved transport and security policy
//!
//! ## Contract
//!
//! - `Struct`: `Transport`, `RequireToken`, `TLS`, `LoopbackOnly`.
//! - `LoopbackPolicy::Const`, `BridgePolicy::Const`, `RemotePolicy::Const`,
//!   `DisabledPolicy::Const`: the four named policy presets.
//!
//! ## Limits
//!
//! - A data shape and presets only; `PolicyResolve` maps records onto it.

use super::TLS;

use super::Transport;

pub mod BridgePolicy;

pub mod DisabledPolicy;

pub mod LoopbackPolicy;

pub mod RemotePolicy;

/// Resolved Vine transport and security policy for one route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Vine transport mode.
	pub Transport:Transport::Enum,

	/// Whether a session token is required on every request.
	pub RequireToken:bool,

	/// TLS requirement.
	pub TLS:TLS::Enum,

	/// Whether binds and peers must be loopback addresses.
	pub LoopbackOnly:bool,
}
