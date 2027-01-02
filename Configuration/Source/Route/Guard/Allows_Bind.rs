//! # Vine::Route::Security::Guard::Allows_Bind: may this address be bound?
//!
//! ## Contract
//!
//! - `Fn(Policy::RoutePolicy, IpAddr) -> bool`: loopback addresses always;
//!   non-loopback only for a `Remote` policy with `TLS=Required`.
//!
//! ## Limits
//!
//! - A predicate only; `Assert_Bind::Fn` turns a refusal into an error.

/// Whether `Address` may be bound under `Policy`.
pub fn Fn(Policy: &Policy::RoutePolicy, Address: IpAddr) -> bool {
	if Address.is_loopback() {
		return true;
	}

	Policy.Transport == Transport::RouteTransport::Remote
		&& Policy.TLS == TLS::RouteTLS::Required
		&& !Policy.LoopbackOnly
}

use std::net::IpAddr;

use super::super::{Policy, TLS, Transport};
