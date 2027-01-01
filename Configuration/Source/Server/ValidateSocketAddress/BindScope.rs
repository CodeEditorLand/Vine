//! # Vine::Server::ValidateSocketAddress::BindScope: which addresses may bind
//!
//! ## Contract
//!
//! - `ValidateSocketAddressBindScope`: `Loopback` (only a loopback address) or `Any` (any address the
//!   operator selected).
//!
//! ## Limits
//!
//! - A classification only; `FnScoped::Fn` applies it.

/// Which addresses a listener may bind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidateSocketAddressBindScope {

	/// Only a loopback address (`127.0.0.0/8`, `::1`).
	Loopback,

	/// Any address the operator selected.
	Any,
}
