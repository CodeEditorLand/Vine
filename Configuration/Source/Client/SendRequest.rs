//! # Client::SendRequest: send a request and await the reply
//!
//! ## What this is
//!
//! Validates method-name length and message size, prefers the streaming
//! multiplexer when `LAND_VINE_STREAMING=1` and the `multiplexer` feature are
//! on (falling through to unary only when the stream attempt was provably not
//! sent), enforces a per-call deadline and updates per-connection metadata.
//! `FnCancellable` adds a `watch` cancel signal (`CancelOperation` sent,
//! `RequestCanceled` returned); a non-zero timeout is used as given, `0` uses
//! `Policy::RequestTimeoutMs`.
//!
//! ## What it refuses
//!
//! - An oversized method name or message, a timeout (`RequestTimeout`), a
//!   cancellation (`RequestCanceled`), and sends after `MarkShutdown`.
//!
//! Implementation detail: `NeverCancelled` is read by `Fn` alone - it hands
//! back a receiver whose sender is never dropped, so the plain call cannot be
//! cancelled - and so it lives here rather than at its own address.

use std::{sync::OnceLock, time::Duration};

use serde_json::{Value, from_slice, to_vec};

use tokio::{sync::watch, time::timeout};

use crate::{
	Client::{
		IsShuttingDown,
		Shared::{
			RecordSideCarFailure,
			SIDECAR_CLIENTS,
			UpdateSideCarActivity,
			ValidateMessageSize,
		},
	},
	Error::VineError,
	Generated::{CancelOperationRequest, GenericRequest},
	dev_log,
};

pub mod Cancellable;

/// Send a request and await a response. Validates method-name length and
/// message size, prefers the streaming multiplexer wh
pub async fn Fn(
	SideCarIdentifier:&str,

	Method:String,

	Parameters:Value,

	TimeoutMilliseconds:u64,
) -> Result<Value, VineError> {

	Cancellable::Fn(
		SideCarIdentifier,

		Method,

		Parameters,

		TimeoutMilliseconds,

		NeverCancelled(),
	)
	.await
}

fn NeverCancelled() -> watch::Receiver<bool> {

	static CHANNEL:OnceLock<(watch::Sender<bool>, watch::Receiver<bool>)> =
		OnceLock::new();

	CHANNEL.get_or_init(|| watch::channel(false)).1.clone()
}
