//! # Client::State::Shared::Limits::Interval: the health-check window
//!
//! ## Contract
//!
//! - `Const: u64 = 30000`: a 30000 millisecond window constant.
//!
//! ## Limits
//!
//! - No client path reads it: `CheckSideCarHealth` treats an idle connection as
//!   `Ready` and reports idleness separately through `IdleFor`. A connection
//!   past this window is not reported unhealthy.

/// A 30000 millisecond window constant.
pub const Const: u64 = 30000;
