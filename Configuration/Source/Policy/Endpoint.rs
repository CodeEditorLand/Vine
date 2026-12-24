//! # Vine::Policy::Endpoint: default ports and loopback addresses
//!
//! ## Contract
//!
//! - Declares `MountainPort`, `CocoonPort`, `AirPort`, `MountainAddress`,
//!   `CocoonAddress` and `AirAddress`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the values.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod AirAddress;

pub mod AirPort;

pub mod CocoonAddress;

pub mod CocoonPort;

pub mod MountainAddress;

pub mod MountainPort;
