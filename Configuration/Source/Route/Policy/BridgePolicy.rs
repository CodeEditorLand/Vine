//! # Vine::Route::Security::Policy::BridgePolicy: bridge preset
//!
//! ## Contract
//!
//! - `Const`: bridge policy: generic envelope hop on loopback.
//!
//! ## Limits
//!
//! - A preset value only.

/// Bridge policy: generic envelope hop on loopback.
pub const Const: RoutePolicy = RoutePolicy {
	Transport: Transport::RouteTransport::Bridge,

	RequireToken: true,

	TLS: TLS::RouteTLS::Optional,

	LoopbackOnly: true,
};

use super::{
	super::{TLS, Transport},
	RoutePolicy,
};
