//! # Vine::Route::Guard::Allows_Bind: may this address be bound?
//!
//! ## Contract
//!
//! - `Fn(Policy::Struct, IpAddr) -> bool`: loopback addresses always;
//!   non-loopback only for a `Remote` policy with `TLS=Required`.
//!
//! ## Limits
//!
//! - A predicate only; `Assert_Bind::Fn` turns a refusal into an error.

/// Whether `Address` may be bound under `Policy`.
pub fn Fn(Policy:&Policy::Struct, Address:IpAddr) -> bool {
	if Address.is_loopback() {
		return true;
	}

	Policy.Transport == Transport::Enum::Remote
		&& Policy.TLS == TLS::Enum::Required
		&& !Policy.LoopbackOnly
}

use std::net::IpAddr;

use super::super::Policy;

use super::super::TLS;

use super::super::Transport;
