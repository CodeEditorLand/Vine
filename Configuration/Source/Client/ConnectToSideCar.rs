//! Establish a gRPC connection to a Cocoon sidecar with exponential
//! back-off retry. On success initialises the per-connection metadata
//! tracked by `Shared::CONNECTION_METADATA`.
//!
//! ## One attempt per peer
//!
//! Concurrent callers for the same identifier share one connection attempt
//! through a per-identifier gate, and a caller that arrives after the client is
//! already pooled returns immediately. Without the gate two attempts could both
//! insert a client and publish metadata in the wrong order.
//!
//! ## One budget
//!
//! The retry loop runs against a single monotonic deadline that covers
//! resolution, connect and back-off. The first retry waits
//! `Retry::Delay::Const` (200 ms), not twice it, and every wait is clamped to
//! the remaining budget.

use std::time::{Duration, Instant};

use bbtree::BBTreeMap;
use lazy_static::lazy_static;

use crate::{
	Client::{
		Endpoint,
		Shared::{
			CONNECTION_METADATA,
			ConnectionMetadata,
			NextGeneration,
			Notify,
			SIDECAR_CLIENTS,
		},
		TryConnectSingle,
	},
	Error::VineError,
	dev_log,
};

/// The total wall-clock budget for one connect, including every retry.
const CONNECT_BUDGET:Duration = crate::Policy::ConnectBudget;

lazy_static! {

	/// One gate per sidecar identifier, so concurrent connects share a single
	/// attempt instead of racing to insert two clients.
	static ref CONNECT_GATES:
		BBTreeMap<String, std::sync::Arc<tokio::sync::Mutex<()>>> =
		BBTreeMap::new();
}

/// Establish a gRPC connection to a Cocoon sidecar with exponential back-off
/// retry. On success initialises the per-connection metadata tracked by
/// `Shared::CONNECTION_METADATA`.
pub async fn Fn(
	SideCarIdentifier:String,

	Address:String,
) -> Result<(), VineError> {
	dev_log!(
		"grpc",
		"[VineClient] Connecting to sidecar '{}' at '{}'...",
		SideCarIdentifier,
		Address
	);

	let Endpoint = Endpoint::Endpoint::Parse(&Address)?;

	// Single-flight: one attempt per identifier at a time.
	let Gate = {
		let mut Gate = None;

		let _ = CONNECT_GATES.update_or_insert(
			SideCarIdentifier.clone(),
			std::sync::Arc::new(tokio::sync::Mutex::new(())),
			|_, Existing, _| {
				Gate = Some(Existing.clone());
			},
		);

		Gate.unwrap_or_else(|| std::sync::Arc::new(tokio::sync::Mutex::new(())))
	};

	let _GateGuard = Gate.lock().await;

	if SIDECAR_CLIENTS.contains_key(&SideCarIdentifier) {
		dev_log!(
			"grpc",
			"[VineClient] sidecar '{}' is already connected; reusing it",
			SideCarIdentifier
		);

		return Ok(());
	}

	let Deadline = Instant::now() + CONNECT_BUDGET;

	let mut LastError = None;

	for Attempt in 1..=crate::Client::Shared::Attempts::Const {
		if Instant::now() >= Deadline {
			break;
		}

		let Result =
			TryConnectSingle::FnWithEndpoint(&SideCarIdentifier, &Endpoint)
				.await;

		if Result.is_ok() {
			let _ = CONNECTION_METADATA.insert(
				SideCarIdentifier.clone(),
				ConnectionMetadata {
					Generation:NextGeneration(),

					LastActivity:Instant::now(),

					FailureCount:0,

					IsHealthy:true,
				},
			);

			dev_log!(
				"grpc",
				"[VineClient] Successfully connected to sidecar '{}'",
				SideCarIdentifier
			);

			// Unblock any `WaitForClientConnection` callers immediately.
			Notify::Fire::Fn(&SideCarIdentifier);

			return Result;
		}

		LastError = Some(Result.unwrap_err());

		if Attempt < crate::Client::Shared::Attempts::Const {
			let DelayMilliseconds = crate::Client::Shared::Retry::Delay::Const
				.saturating_mul(2_u64.saturating_pow((Attempt - 1) as u32))
				.min(crate::Client::Shared::Retry::Ceiling::Const);

			let Remaining = Deadline.saturating_duration_since(Instant::now());

			if Remaining.is_zero() {
				break;
			}

			tokio::time::sleep(
				Duration::from_millis(DelayMilliseconds).min(Remaining),
			)
			.await;
		}
	}

	Err(LastError.unwrap_or_else(|| {
		VineError::RPCError(
			"Connection failed within the connect budget".to_string(),
		)
	}))
}
