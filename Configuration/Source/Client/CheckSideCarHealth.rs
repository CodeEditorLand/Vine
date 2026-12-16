//! Health of one sidecar connection.
//!
//! ## What this is
//!
//! [`Fn`] answers "may this connection carry a call now?"; [`State::Of`]
//! answers the finer question with a typed state.
//!
//! ## Why it exists
//!
//! The old predicate folded three different facts into one boolean: no
//! activity for 30 seconds counted as unhealthy (an idle sidecar is not a dead
//! one), and the failure comparison was `> 10`, so the eleventh consecutive
//! failure - not the tenth - evicted the client.
//!
//! ## What it refuses
//!
//! - An inference from silence: idleness is reported, never treated as failure.
//! - A business error as a connection failure: only transport-level evidence is
//!   recorded (see [`crate::Error::Classification`]).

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
	/// Classify a connection.
	pub fn Of(SideCarIdentifier:&str) -> Result<State, VineError> {
		let Metadata = CONNECTION_METADATA.lock();

		match Metadata.get(SideCarIdentifier) {
			Some(Connection) => {
				let Exhausted = Connection.FailureCount
					>= crate::Client::Shared::Attempts::Const;

				if !Connection.IsHealthy || Exhausted {
					Ok(State::Degraded)
				} else {
					Ok(State::Ready)
				}
			},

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
	let Metadata = CONNECTION_METADATA.lock();

	Metadata.get(SideCarIdentifier).map(|Connection| {
		Instant::now().saturating_duration_since(Connection.LastActivity)
	})
}

/// Health check: a client exists and has not exhausted its failure budget.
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

	static COUNTER:AtomicUsize = AtomicUsize::new(0);

	fn Identifier() -> String {
		format!("health-test-{}", COUNTER.fetch_add(1, Ordering::AcqRel))
	}

	fn Install(Name:&str, Failures:usize, Healthy:bool, Idle:Duration) {
		CONNECTION_METADATA.lock().insert(
			Name.to_string(),
			ConnectionMetadata {
				Generation:NextGeneration(),

				LastActivity:Instant::now() - Idle,

				FailureCount:Failures,

				IsHealthy:Healthy,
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
			crate::Client::Shared::Attempts::Const - 1,
			true,
			Duration::from_secs(1),
		);

		assert_eq!(State::Of(&Name).ok(), Some(State::Ready));

		Install(
			&Name,
			crate::Client::Shared::Attempts::Const,
			true,
			Duration::from_secs(1),
		);

		assert_eq!(State::Of(&Name).ok(), Some(State::Degraded));
	}
}
