//! # Vine::Multiplexer::Test::Support: shared response and instance fixtures
//!
//! ## Contract
//!
//! - `Schema index`: declares `ErrorResponse`, `Fixture`, `Response`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod ErrorResponse;

pub mod Fixture;

pub mod Response;
