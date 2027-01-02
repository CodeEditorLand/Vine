//! # Client::Connection::TryConnectSingle::FnWithEndpoint: one attempt from a parsed endpoint
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Endpoint>) -> Result<(), VineError>`: builds a
//!   tonic channel, connects, pins the codec limits to `Client::State::Shared::Limits::Message::Const`, stores
//!   the client in `SIDECAR_CLIENTS` and, under `LAND_VINE_STREAMING=1` with
//!   the `multiplexer` feature, opens the streaming multiplexer.
//! - `MUST` tune the channel unless `LAND_TONIC_TUNED=0`: `tcp_nodelay`, 4 MB
//!   stream / 16 MB connection windows, adaptive window, 1024 concurrency, 30 s
//!   request timeout and 5 s connect timeout.
//! - `MUST` tolerate a multiplexer open failure: it is logged and the unary
//!   client stays in the pool.
//! - Refuses a malformed endpoint, a channel build or connect failure
//!   (`VineError` via `V!`).
//!
//! ## Limits
//!
//! - One attempt only: no retry and no
//!   `Policy::Transport::ConnectBudget::Const` deadline of its own;
//!   `ConnectToSideCar` bounds this attempt with the remaining budget.
//! - Does not guarantee the multiplexer is open; unary remains the fallback,
//!   and without the `multiplexer` feature `LAND_VINE_STREAMING=1` only logs.

/// Single connection attempt from a parsed endpoint.
pub async fn Fn(
	SideCarIdentifier: &str,

	Endpoint: &Endpoint,
) -> Result<(), VineError> {
	let UseTLS = crate::Security::TLS::TLSEnabled::Fn();

	crate::Route::Security::Guard::Require_TLS::Fn(
		&crate::Route::Security::PolicyResolve::Policy_From_Env::Fn(),
	)?;

	let EndpointURL = if UseTLS {
		format!("https://{}", Endpoint.Authority())
	} else {
		Endpoint.URL()
	};

	let UseTuned = Hosted::Environment::Read::String("LAND_TONIC_TUNED")
		.as_deref()
		!= Some("0");

	let mut Channel = V!(RPC_Error(
		tonic::transport::Channel::from_shared(EndpointURL),
		"Failed to create channel"
	))?;

	if let Some(TLS) = crate::Security::TLS::ClientTLSFromEnv::Fn()? {
		Channel = V!(RPC_Error(
			Channel.tls_config(TLS),
			"Failed to configure TLS for channel"
		))?;
	}

	if UseTuned {
		Channel = Channel
			.tcp_nodelay(true)
			.http2_keep_alive_interval(Duration::from_secs(10))
			.keep_alive_timeout(Duration::from_secs(20))
			.http2_adaptive_window(true)
			.initial_stream_window_size(4 * 1024 * 1024)
			.initial_connection_window_size(16 * 1024 * 1024)
			.concurrency_limit(1024)
			.buffer_size(256 * 1024)
			.timeout(Duration::from_secs(30))
			.connect_timeout(Duration::from_secs(5));
	}

	// Pin the codec limits to `Client::State::Shared::Limits::Message::Const` so the wire bound
	// matches `ValidateMessageSize` instead of tonic's implicit defaults.
	let Client = CocoonClient::new(V!(RPC_Error(
		Channel.connect().await,
		"Failed to connect"
	))?)
	.max_decoding_message_size(Message::Const)
	.max_encoding_message_size(Message::Const);

	let _ =
		SIDECAR_CLIENTS.insert(SideCarIdentifier.to_string(), Client.clone());

	#[cfg(feature = "multiplexer")]
	{
		if crate::Client::Dispatch::StreamingEnabled::Fn() {
			match crate::Multiplexer::Core::Multiplexer::MultiplexerMultiplexer::Open(
				SideCarIdentifier.to_string(),
				Client,
			)
			.await
			{
				Ok(_) => {
					dev_log!(
						"grpc",
						"[VineClient] streaming multiplexer opened for \
						 sidecar '{}'",
						SideCarIdentifier
					);
				},

				Err(Error) => {
					dev_log!(
						"grpc",
						"warn: [VineClient] streaming multiplexer open failed \
						 for '{}' ({}); falling back to unary",
						SideCarIdentifier,
						Error
					);
				},
			}
		}
	}

	#[cfg(not(feature = "multiplexer"))]
	{
		if crate::Client::Dispatch::StreamingEnabled::Fn() {
			dev_log!(
				"grpc",
				"[VineClient] LAND_VINE_STREAMING=1 set but the `multiplexer` \
				 cargo feature is disabled; using unary"
			);
		}

		// Keep Client used so the compiler doesn't warn under
		// --no-default-features.
		let _ = &Client;
	}

	Ok(())
}

use std::time::Duration;

use crate::{
	Client::{
		Contract::Endpoint::Endpoint::EndpointEndpoint as Endpoint,
		State::Shared::{
			Contract::CocoonClient::ContractCocoonClient as CocoonClient,
			Limits::Message,
			Registry::SideCarClients::Const as SIDECAR_CLIENTS,
		},
	},
	Error::VineError::ErrorVineError as VineError,
	dev_log,
};
