//! # Client::CheckSideCarHealth: health of one sidecar connection
//!
//! ## Contract
//!
//! - `State::Of(<SideCarIdentifier>) -> Result<State, VineError>`: returns
//!   `Absent` when no metadata entry exists, `Degraded` when `IsHealthy` is
//!   false or `FailureCount >= Attempt::Const`, and `Ready` otherwise; always
//!   returns `Ok`.
//! - `Fn(<SideCarIdentifier>) -> Result<bool, VineError>`: `true` for `Ready`,
//!   `false` for `Degraded`, and `Err(VineError::ClientNotConnected)` for
//!   `Absent`.
//! - `IdleFor(<SideCarIdentifier>) -> Option<Duration>`: time since
//!   `LastActivity`, or `None` when absent.
//! - `MUST NOT` treat idleness as failure; only `IsHealthy` and the failure
//!   budget decide health.
//!
//! ## Limits
//!
//! - Does not record failures itself; `RecordSideCarFailure` in
//!   `Client::Shared` owns the counter and eviction.

use std::time::{Duration, Instant};

use crate::{Client::Shared::CONNECTION_METADATA, Error::VineError};

/// The typed health of one connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {

	/// No client is registered for this identifier.
	Absent,

	/// The connection is healthy and may carry calls.
	Ready,

	/// The connection is present but the failure count reached the budget.
	Degraded,
}

impl State {

	/// Classify a connection; returns `Ok(State::Absent)` when no metadata
	/// entry is registered.
	pub fn Of(SideCarIdentifier:&str) -> Result<State, VineError> {
		match CONNECTION_METADATA.read(SideCarIdentifier, |_, Connection| {
			let Exhausted = Connection.FailureCount
				>= crate::Client::Shared::Attempt::Const;

			if !Connection.IsHealthy || Exhausted {
				State::Degraded
			} else {
				State::Ready
			}
		}) {
			Some(State) => Ok(State),

			None => Ok(State::Absent),
		}
	}

	/// True only for [`State::Ready`].
	pub fn IsReady(self) -> bool { self == State::Ready }
}

/// How long ago the connection last carried a successful call.
///
/// Idleness is reported separately from health: a quiet sidecar is still ready.
pub fn IdleFor(SideCarIdentifier:&str) -> Option<Duration> {

	CONNECTION_METADATA.read(SideCarIdentifier, |_, Connection| {
		Instant::now().saturating_duration_since(Connection.LastActivity)
	})
}

/// Health check: a client exists and has not exhausted its failure budget.
///
/// # Errors
///
/// Returns `VineError::ClientNotConnected` when no metadata entry is
/// registered for `SideCarIdentifier`.
pub fn Fn(SideCarIdentifier:&str) -> Result<bool, VineError> {

	match State::Of(SideCarIdentifier)? {
		State::Ready => Ok(true),

		State::Degraded => Ok(false),

		State::Absent => {
			Err(VineError::ClientNotConnected(SideCarIdentifier.to_string()))
		},
	}
}

#[cfg(test)]
mod Tests {
	use std::sync::atomic::{AtomicUsize, Ordering};

	use super::*;

	use crate::Client::Shared::{ConnectionMetadata, NextGeneration};

	static Counter:AtomicUsize = AtomicUsize::new(0);

	fn Identifier() -> String {
		format!("health-test-{}", Counter.fetch_add(1, Ordering::AcqRel))
	}

	fn Install(Name:&str, Failures:usize, Healthy:bool, Idle:Duration) {
		let _ = CONNECTION_METADATA.insert(
			Name.to_string(),

			ConnectionMetadata {
				FailureCount:Failures,

				Generation:NextGeneration(),

				IsHealthy:Healthy,

				LastActivity:Instant::now() - Idle,
			},
		);
	}

	#[test]
	fn AnAbsentConnectionIsAbsent() {
		assert_eq!(State::Of(&Identifier()).ok(), Some(State::Absent));

		assert!(Fn(&Identifier()).is_err());
	}

	#[test]
	fn AHealthyConnectionIsReady() {
		let Name = Identifier();

		Install(&Name, 0, true, Duration::from_secs(1));

		assert_eq!(State::Of(&Name).ok(), Some(State::Ready));

		assert_eq!(Fn(&Name).ok(), Some(true));
	}

	#[test]
	fn AnIdleConnectionIsStillReady() {
		let Name = Identifier();

		Install(&Name, 0, true, Duration::from_secs(3600));

		assert_eq!(State::Of(&Name).ok(), Some(State::Ready));

		assert!(IdleFor(&Name).unwrap() >= Duration::from_secs(3600));
	}

	#[test]
	fn TheFailureBudgetIsTenNotEleven() {
		let Name = Identifier();

		Install(
			&Name,

			crate::Client::Shared::Attempt::Const - 1,

			true,

			Duration::from_secs(1),
		);

		assert_eq!(State::Of(&Name).ok(), Some(State::Ready));

		Install(
			&Name,

			crate::Client::Shared::Attempt::Const,

			true,

			Duration::from_secs(1),
		);

		assert_eq!(State::Of(&Name).ok(), Some(State::Degraded));
	}
}
