//! # Vine::Policy::Test: process-wide transport value tests
//!
//! ## Contract
//!
//! - Exercises the endpoint defaults and the default request timeout.
//!
//! ## Limits
//!
//! - Unit tests only; they do not bind a socket.
//!
//! Schema index: this file declares its test leaves and holds no test of its
//! own.

mod EveryDefaultAddressIsLoopback;

mod TheAddressStringsCarryTheDeclaredPorts;

mod TheTimeoutIsTheDefaultTheClientUses;
