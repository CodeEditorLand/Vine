//! Send a request and await a response. Validates method-name length and
//! message size, prefers the streaming multiplexer when
//! `LAND_VINE_STREAMING=1` is on and the `multiplexer` cargo feature is
//! enabled (falls through to unary only when the streaming attempt was
//! provably not sent), enforces a per-call deadline, and updates
//! per-connection activity / failure metadata on completion.
//!
//! ## Timeout policy
//!
//! A caller's non-zero `TimeoutMilliseconds` is used as given; `0` selects
//! [`crate::Policy::RequestTimeoutMs`] (5 000 ms). There is no hidden ceiling
//! and no claim of one: a caller that wants a bound passes it explicitly. The
//! previous documentation named a 15 000 ms hard upper bound that no code
//! enforced.
//!
//! [`FnCancellable`] additionally accepts a `watch::Receiver<bool>` cancel
//! signal; when the sender flips it to `true` mid-flight the call is abandoned,
//! a `CancelOperation` carrying the wire `RequestIdentifier` is sent on the
//! same client channel, and [`VineError::RequestCanceled`] is returned. A
//! timeout does the same before returning [`VineError::RequestTimeout`].
//! [`Fn`] delegates to it with a never-cancelled signal.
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
