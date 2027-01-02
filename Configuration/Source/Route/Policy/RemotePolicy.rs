//! # Vine::Route::Security::Policy::RemotePolicy: remote preset
//!
//! ## Contract
//!
//! - `Const`: remote policy: non-loopback gRPC with token and TLS required.
//!
//! ## Limits
//!
//! - A preset value only.

/// Remote policy: non-loopback gRPC with token and TLS required.
pub const Const: RoutePolicy = RoutePolicy {
	Transport: Transport::RouteTransport::Remote,

	RequireToken: true,

	TLS: TLS::RouteTLS::Required,

	LoopbackOnly: false,
};

use super::{
	super::{TLS, Transport},
	RoutePolicy,
};
