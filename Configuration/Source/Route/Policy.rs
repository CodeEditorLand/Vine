//! # Vine::Route::Security::Policy: resolved transport and security policy
//!
//! ## Contract
//!
//! - `RoutePolicy`: `Transport`, `RequireToken`, `TLS`, `LoopbackOnly`.
//! - `LoopbackPolicy::Const`, `BridgePolicy::Const`, `RemotePolicy::Const`,
//!   `DisabledPolicy::Const`: the four named policy presets.
//!
//! ## Limits
//!
//! - A data shape and presets only; `PolicyResolve` maps records onto it.
//! - Classification: closed const policy value (Copy; constructed in const
//!   `Route::Environment::Table::Routes::Const` and the four named presets) - a slot/value
//!   payload (Atom-like), not a Container row; identity-bearing rows live in
//!   the owning `Common::Domain::Route` tables.

#[path = "Policy/BridgePolicy.rs"]
pub mod BridgePolicy;

#[path = "Policy/DisabledPolicy.rs"]
pub mod DisabledPolicy;

#[path = "Policy/LoopbackPolicy.rs"]
pub mod LoopbackPolicy;

#[path = "Policy/RemotePolicy.rs"]
pub mod RemotePolicy;

/// Resolved Vine transport and security policy for one route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoutePolicy {
	/// Vine transport mode.
	pub Transport: Transport::RouteTransport,

	/// Whether a session token is required on every request.
	pub RequireToken: bool,

	/// TLS requirement.
	pub TLS: TLS::RouteTLS,

	/// Whether binds and peers must be loopback addresses.
	pub LoopbackOnly: bool,
}

use super::{TLS, Transport};
