//! # Vine::Policy::Endpoint::AirAddress: default Air bind address
//!
//! ## Contract
//!
//! - `Const: &str`: default Air bind address (loopback), projected from
//!   `Common::Generated::Endpoint::AirgRPC_DefaultAddress`.
//!
//! ## Limits
//!
//! - A default; route policy may refuse a non-loopback override.

/// Default Air bind address (loopback).
pub const Const: &str = Common::Generated::Endpoint::AirgRPC_DefaultAddress;
