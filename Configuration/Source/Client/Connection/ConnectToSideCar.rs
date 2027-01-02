//! # Client::Connection::ConnectToSideCar: connect with backoff
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Address>) -> Result<(), VineError>`: parses
//!   `Address` through `Client::Contract::Endpoint::Endpoint::Parse`, serialises attempts per identifier
//!   behind a `tokio` mutex, returns `Ok(())` when the identifier is already
//!   pooled, and otherwise calls `TryConnectSingle::FnWithEndpoint::Fn` up to
//!   `Client::State::Shared::Limits::Attempt::Const` times before the
//!   `Policy::Transport::ConnectBudget::Const` deadline; each attempt is
//!   bounded by what remains of that budget.
//! - `MUST` clamp each wait to `Client::State::Shared::Retry::Delay::Const * 2^(Attempt - 1)`, to
//!   `Client::State::Shared::Retry::Ceiling::Const`, and to the remaining budget.
//! - On success inserts `ConnectionMetadata` (fresh generation, healthy, zero
//!   failures) and fires `Client::State::Shared::Notify::Fire::Fn`.
//! - Refuses an unparsable endpoint and a connect that exhausts the budget
//!   (`Result`; the last attempt error, `VineError::ConnectionFailed` when an
//!   attempt outlives the remaining budget, or `VineError::RPCError` when no
//!   attempt ran).
//!
//! ## Limits
//!
//! - Does not verify the peer beyond the connect handshake, and does not retry
//!   past `Client::State::Shared::Limits::Attempt::Const`.
//! - A timed-out attempt spends the remaining budget; the call returns
//!   `VineError::ConnectionFailed` instead of retrying past the deadline.

pub mod ConnectBudget;

lazy_static! {

	/// One gate per sidecar identifier, so concurrent connects share a single
	/// attempt instead of racing to insert two clients.
	static ref CONNECT_GATES:
		BBTreeMap<String, std::sync::Arc<tokio::sync::Mutex<()>>> =
		BBTreeMap::new();
}

/// Establish a gRPC connection to a Cocoon sidecar with exponential back-off
/// retry. On success initialises the per-connection metadata tracked by
/// `Client::State::Shared::Registry::ConnectionMetadataMap::Const`.
pub async fn Fn(
	SideCarIdentifier: String,

	Address: String,
) -> Result<(), VineError> {
	dev_log!(
		"grpc",
		"[VineClient] Connecting to sidecar '{}' at '{}'...",
		SideCarIdentifier,
		Address
	);

	let Endpoint = Endpoint::Parse(&Address)?;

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

	let Clock = Hosted::Time::System_Clock::System_Clock::New();

	let Deadline = Clock.Uptime() + ConnectBudget::Const;

	let mut LastError = None;

	for Attempt in 1..=Attempt::Const {
		let Remaining = Deadline.saturating_sub(Clock.Uptime());

		if Remaining.is_zero() {
			break;
		}

		// One attempt is bounded by what is left of the shared budget, so a
		// connect that hangs cannot outlive
		// `Policy::Transport::ConnectBudget::Const`.
		let Result = match tokio::time::timeout(
			Remaining,
			TryConnectSingle::FnWithEndpoint::Fn(&SideCarIdentifier, &Endpoint),
		)
		.await
		{
			Ok(Result) => Result,

			Err(_) => {
				LastError = Some(VineError::ConnectionFailed {
					SideCarIdentifier: SideCarIdentifier.clone(),

					Address: Address.clone(),

					Reason: format!(
						"connect attempt did not finish within the {:?} \
						 connect budget",
						ConnectBudget::Const
					),
				});

				break;
			},
		};

		if Result.is_ok() {
			let _ = CONNECTION_METADATA.insert(
				SideCarIdentifier.clone(),
				ConnectionMetadata::RegistryConnectionMetadata {
					FailureCount: 0,

					Generation: NextGeneration(),

					IsHealthy: true,

					LastActivity: Hosted::Time::System_Clock::System_Clock::Instant_Now(),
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

		if Attempt < Attempt::Const {
			let DelayMilliseconds = Hosted::Backoff::Millis::Fn(
				Attempt.saturating_sub(1) as u32,
				Retry::Delay::Const,
				Retry::Ceiling::Const,
			);

			let Remaining = Deadline.saturating_sub(Clock.Uptime());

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

use std::time::Duration;

use bbtree::BBTreeMap;
use lazy_static::lazy_static;

use crate::{
	Client::{
		Connection::TryConnectSingle,
		Contract::Endpoint::Endpoint::EndpointEndpoint as Endpoint,
		State::Shared::{
			Limits::Attempt,
			Notify,
			Operations::NextGeneration::Fn as NextGeneration,
			Registry::{
				ConnectionMetadata,
				ConnectionMetadataMap::Const as CONNECTION_METADATA,
				SideCarClients::Const as SIDECAR_CLIENTS,
			},
			Retry,
		},
	},
	Error::VineError::ErrorVineError as VineError,
	dev_log,
};
