//! # Vine::Route::Security::Guard::Allows_Peer: may this peer connect?
//!
//! ## Contract
//!
//! - `Fn(Policy::RoutePolicy, IpAddr) -> bool`: loopback addresses always;
//!   non-loopback only for a `Remote` policy with `TLS=Required`.
//!
//! ## Limits
//!
//! - Same rule as `Allows_Bind::Fn`.

/// Whether `Address` may connect under `Policy`.
pub fn Fn(Policy: &Policy::RoutePolicy, Address: IpAddr) -> bool {
	Allows_Bind::Fn(Policy, Address)
}

use std::net::IpAddr;

use super::{super::Policy, Allows_Bind};
