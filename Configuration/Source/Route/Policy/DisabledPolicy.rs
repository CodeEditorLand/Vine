//! # Vine::Route::Security::Policy::DisabledPolicy: disabled preset
//!
//! ## Contract
//!
//! - `Const`: disabled policy: Vine gRPC is not in the route path.
//!
//! ## Limits
//!
//! - A preset value only.

/// Disabled policy: Vine gRPC is not in the route path.
pub const Const: RoutePolicy = RoutePolicy {
	Transport: Transport::RouteTransport::Disabled,

	RequireToken: true,

	TLS: TLS::RouteTLS::Optional,

	LoopbackOnly: true,
};

use super::{
	super::{TLS, Transport},
	RoutePolicy,
};
