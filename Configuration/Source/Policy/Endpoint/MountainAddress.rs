//! # Vine::Policy::Endpoint::MountainAddress: default Mountain bind address
//!
//! ## Contract
//!
//! - `Const: &str`: default Mountain bind address (loopback), projected from
//!   `Common::Generated::Endpoint::MountaingRPC_LoopbackV6Address`.
//!
//! ## Limits
//!
//! - A default; route policy may refuse a non-loopback override.

/// Default Mountain bind address (loopback).
pub const Const: &str =
	Common::Generated::Endpoint::MountaingRPC_LoopbackV6Address;
