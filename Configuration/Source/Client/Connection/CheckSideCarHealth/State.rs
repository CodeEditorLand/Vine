//! # Client::Connection::CheckSideCarHealth::State: typed connection health
//!
//! ## Contract
//!
//! - `CheckSideCarHealthStateEnum`: `Absent`, `Ready` or `Degraded`.
//! - `Of::Fn`: classifies a connection from its metadata.
//! - `IsReady::Fn`: true only for `Ready`.
//!
//! ## Limits
//!
//! - A classification only; it does not record failures.

pub mod IsReady;

pub mod Of;

/// The typed health of one connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckSideCarHealthStateEnum {

	/// No client is registered for this identifier.
	Absent,

	/// The connection is healthy and may carry calls.
	Ready,

	/// The connection is present but the failure count reached the budget.
	Degraded,
}
