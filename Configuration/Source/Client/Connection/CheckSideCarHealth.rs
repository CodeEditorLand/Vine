//! # Client::Connection::CheckSideCarHealth: health of one sidecar connection
//!
//! ## Contract
//!
//! - `State::CheckSideCarHealthStateEnum::Of(<SideCarIdentifier>) ->
//!   Result<State::CheckSideCarHealthStateEnum, VineError>`: returns `Absent`
//!   when no metadata entry exists, `Degraded` when `IsHealthy` is false or
//!   `FailureCount >= Client::State::Shared::Limits::Attempt::Const`, and `Ready` otherwise; always returns
//!   `Ok`.
//! - `Fn(<SideCarIdentifier>) -> Result<bool, VineError>`: `true` for `Ready`,
//!   `false` for `Degraded`, and `Err(VineError::ClientNotConnected)` for
//!   `Absent`.
//! - `IdleFor::Fn(<SideCarIdentifier>) -> Option<Duration>`: time since
//!   `LastActivity`, or `None` when absent.
//! - `MUST NOT` treat idleness as failure; only `IsHealthy` and the failure
//!   budget decide health.
//!
//! ## Limits
//!
//! - Does not record failures itself; `RecordSideCarFailure` in
//!   `Client::State::Shared` owns the counter and eviction.

/// Health check: a client exists and has not exhausted its failure budget.
///
/// # Errors
///
/// Returns `VineError::ClientNotConnected` when no metadata entry is
/// registered for `SideCarIdentifier`.
pub fn Fn(SideCarIdentifier: &str) -> Result<bool, VineError> {
	match HealthState::Of(SideCarIdentifier)? {
		HealthState::Ready => Ok(true),

		HealthState::Degraded => Ok(false),

		HealthState::Absent => {
			Err(VineError::ClientNotConnected(SideCarIdentifier.to_string()))
		},
	}
}

pub mod IdleFor;

pub mod State;

#[cfg(test)]
mod Tests {
	static Counter: AtomicUsize = AtomicUsize::new(0);

	fn Identifier() -> String {
		format!("health-test-{}", Counter.fetch_add(1, Ordering::AcqRel))
	}

	fn Install(Name: &str, Failures: usize, Healthy: bool, Idle: Duration) {
		let _ = CONNECTION_METADATA.insert(
			Name.to_string(),
			ConnectionMetadata::RegistryConnectionMetadata {
				FailureCount: Failures,

				Generation: NextGeneration(),

				IsHealthy: Healthy,

				LastActivity: Hosted::Time::System_Clock::System_Clock::Instant_Now() - Idle,
			},
		);
	}

	#[test]
	fn AnAbsentConnectionIsAbsent() {
		assert_eq!(
			HealthState::Of(&Identifier()).ok(),
			Some(HealthState::Absent)
		);

		assert!(Fn(&Identifier()).is_err());
	}

	#[test]
	fn AHealthyConnectionIsReady() {
		let Name = Identifier();

		Install(&Name, 0, true, Duration::from_secs(1));

		assert_eq!(HealthState::Of(&Name).ok(), Some(HealthState::Ready));

		assert_eq!(Fn(&Name).ok(), Some(true));
	}

	#[test]
	fn AnIdleConnectionIsStillReady() {
		let Name = Identifier();

		Install(&Name, 0, true, Duration::from_secs(3600));

		assert_eq!(HealthState::Of(&Name).ok(), Some(HealthState::Ready));

		assert!(IdleFor::Fn(&Name).unwrap() >= Duration::from_secs(3600));
	}

	#[test]
	fn TheFailureBudgetIsTenNotEleven() {
		let Name = Identifier();

		Install(
			&Name,
			crate::Client::State::Shared::Limits::Attempt::Const - 1,
			true,
			Duration::from_secs(1),
		);

		assert_eq!(HealthState::Of(&Name).ok(), Some(HealthState::Ready));

		Install(
			&Name,
			crate::Client::State::Shared::Limits::Attempt::Const,
			true,
			Duration::from_secs(1),
		);

		assert_eq!(HealthState::Of(&Name).ok(), Some(HealthState::Degraded));
	}

	use std::{
		sync::atomic::{AtomicUsize, Ordering},
		time::Duration,
	};

	use super::{
		Fn,
		IdleFor,
		State::CheckSideCarHealthStateEnum as HealthState,
	};
	use crate::Client::State::Shared::{
		Operations::NextGeneration::Fn as NextGeneration,
		Registry::{
			ConnectionMetadata,
			ConnectionMetadataMap::Const as CONNECTION_METADATA,
		},
	};
}

use State::CheckSideCarHealthStateEnum as HealthState;

use crate::{
	Client::State::Shared::Registry::ConnectionMetadataMap::Const as CONNECTION_METADATA,
	Error::VineError::ErrorVineError as VineError,
};
