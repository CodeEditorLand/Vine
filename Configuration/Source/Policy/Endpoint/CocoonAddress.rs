//! # Vine::Policy::Endpoint::CocoonAddress: default Extension Host address
//!
//! ## Contract
//!
//! - `Const: &str`: default Extension Host bind address (loopback), projected
//!   from `Common::Generated::Endpoint::CocoongRPC_LoopbackV6Address`.
//!
//! ## Limits
//!
//! - A default; route policy may refuse a non-loopback override.

/// Default Extension Host bind address (loopback).
pub const Const: &str =
	Common::Generated::Endpoint::CocoongRPC_LoopbackV6Address;
