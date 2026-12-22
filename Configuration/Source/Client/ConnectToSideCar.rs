//! # Client::ConnectToSideCar: connect with backoff
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Address>) -> Result<(), VineError>`: parses
//!   `Address` through `Endpoint::Parse`, serialises attempts per identifier
//!   behind a `tokio` mutex, returns `Ok(())` when the identifier is already
//!   pooled, and otherwise calls `TryConnectSingle::FnWithEndpoint` up to
//!   `Attempt::Const` times before the `Policy::ConnectBudget` deadline; each
//!   attempt is bounded by what remains of that budget.
//! - `MUST` clamp each wait to `Delay::Const * 2^(Attempt - 1)`, to
//!   `Ceiling::Const`, and to the remaining budget.
//! - On success inserts `ConnectionMetadata` (fresh generation, healthy, zero
//!   failures) and fires `Notify::Fire::Fn`.
//! - Refuses an unparsable endpoint and a connect that exhausts the budget
//!   (`Result`; the last attempt error, `VineError::ConnectionFailed` when an
//!   attempt outlives the remaining budget, or `VineError::RPCError` when no
//!   attempt ran).
//!
//! ## Limits
//!
//! - Does not verify the peer beyond the connect handshake, and does not retry
//!   past `Attempt::Const`.
//! - A timed-out attempt spends the remaining budget; the call returns
//!   `VineError::ConnectionFailed` instead of retrying past the deadline.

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
const ConnectBudget:Duration = crate::Policy::ConnectBudget;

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

	let Deadline = Instant::now() + ConnectBudget;

	let mut LastError = None;

	for Attempt in 1..=crate::Client::Shared::Attempt::Const {
		let Remaining = Deadline.saturating_duration_since(Instant::now());

		if Remaining.is_zero() {
			break;
		}

		// One attempt is bounded by what is left of the shared budget, so a
		// connect that hangs cannot outlive `Policy::ConnectBudget`.
		let Result = match tokio::time::timeout(
			Remaining,

			TryConnectSingle::FnWithEndpoint(&SideCarIdentifier, &Endpoint),
		)
		.await
		{
			Ok(Result) => Result,

			Err(_) => {
				LastError = Some(VineError::ConnectionFailed {
					SideCarIdentifier:SideCarIdentifier.clone(),

					Address:Address.clone(),

					Reason:format!(
						"connect attempt did not finish within the {:?} \
						 connect budget",
						ConnectBudget
					),
				});

				break;
			},
		};

		if Result.is_ok() {
			let _ = CONNECTION_METADATA.insert(
				SideCarIdentifier.clone(),
				ConnectionMetadata {
					FailureCount:0,

					Generation:NextGeneration(),

					IsHealthy:true,

					LastActivity:Instant::now(),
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

		if Attempt < crate::Client::Shared::Attempt::Const {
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
