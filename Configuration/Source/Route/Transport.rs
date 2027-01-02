//! # Vine::Route::Security::Transport: how Vine's gRPC layer participates in a route
//!
//! ## Contract
//!
//! - `RouteTransport`: `Disabled`, `Loopback`, `Bridge` or `Remote`.
//!
//! ## Limits
//!
//! - A classification only; `Guard` owns the bind/peer rules.

/// How Vine's gRPC layer participates in a route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteTransport {
	/// Vine gRPC is not in the route path.
	Disabled,

	/// gRPC over loopback (token required, TLS optional).
	Loopback,

	/// Generic envelope hop to Mountain (R24 NodeBridge).
	Bridge,

	/// Non-loopback gRPC (token + TLS required).
	Remote,
}
