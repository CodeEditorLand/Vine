//! # Client::Connection::TryConnectSingle: one connection attempt
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Endpoint>) -> Result<(), VineError>`: parses the
//!   endpoint string with `Client::Contract::Endpoint::Endpoint::Parse` and delegates to
//!   `FnWithEndpoint::Fn`.
//! - `FnWithEndpoint::Fn(<SideCarIdentifier>, <Endpoint>) -> Result<(),
//!   VineError>`: builds a tonic channel, connects, pins the codec limits to
//!   `Client::State::Shared::Limits::Message::Const`, stores the client in `SIDECAR_CLIENTS` and, under
//!   `LAND_VINE_STREAMING=1` with the `multiplexer` feature, opens the
//!   streaming multiplexer.
//! - `MUST` tune the channel unless `LAND_TONIC_TUNED=0`: `tcp_nodelay`, 4 MB
//!   stream / 16 MB connection windows, adaptive window, 1024 concurrency, 30 s
//!   request timeout and 5 s connect timeout.
//! - `MUST` tolerate a multiplexer open failure: it is logged and the unary
//!   client stays in the pool.
//! - Refuses a malformed endpoint (`Client::Contract::Endpoint::Endpoint::Parse`), a channel build or
//!   connect failure (`VineError` via `V!`).
//!
//! ## Limits
//!
//! - One attempt only: no retry and no
//!   `Policy::Transport::ConnectBudget::Const` deadline of its own;
//!   `ConnectToSideCar` bounds this attempt with the remaining budget.
//! - Does not guarantee the multiplexer is open; unary remains the fallback,
//!   and without the `multiplexer` feature `LAND_VINE_STREAMING=1` only logs.

/// Single connection attempt from an endpoint string.
///
/// Kept for callers that still pass a string; the string is parsed once by
/// [`Client::Contract::Endpoint::Endpoint::Parse`] and then handed to [`FnWithEndpoint::Fn`].
pub async fn Fn(
	SideCarIdentifier: &str,

	Endpoint: &str,
) -> Result<(), VineError> {
	let Parsed = Endpoint::Parse(Endpoint)?;

	FnWithEndpoint::Fn(SideCarIdentifier, &Parsed).await
}

pub mod FnWithEndpoint;

use crate::{
	Client::Contract::Endpoint::Endpoint::EndpointEndpoint as Endpoint,
	Error::VineError::ErrorVineError as VineError,
};
