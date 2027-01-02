//! # Vine::Route::Security::Policy::LoopbackPolicy: loopback preset
//!
//! ## Contract
//!
//! - `Const`: loopback policy: token required, TLS optional, loopback only.
//!
//! ## Limits
//!
//! - A preset value only.

/// Loopback policy: token required, TLS optional, loopback only.
pub const Const: RoutePolicy = RoutePolicy {
	Transport: Transport::RouteTransport::Loopback,

	RequireToken: true,

	TLS: TLS::RouteTLS::Optional,

	LoopbackOnly: true,
};

use super::{
	super::{TLS, Transport},
	RoutePolicy,
};
