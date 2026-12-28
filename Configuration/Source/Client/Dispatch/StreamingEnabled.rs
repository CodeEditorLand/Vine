//! # Client::Dispatch::StreamingEnabled: the process-stable `LAND_VINE_STREAMING=1` gate
//!
//! ## Contract
//!
//! - `Fn() -> bool`: `true` only when `LAND_VINE_STREAMING` is `"1"`.
//! - `MUST` read the variable once per process and reuse the answer (mechanism:
//!   `OnceLock::get_or_init`), because the streaming multiplexer is opened only
//!   at connection time while this gate is read on every request and
//!   notification.
//!
//! ## Limits
//!
//! - A later change to `LAND_VINE_STREAMING` after the first call is ignored.

/// Whether the streaming multiplexer gate is enabled for this process.
pub fn Fn() -> bool {

	static ENABLED:OnceLock<bool> = OnceLock::new();

	*ENABLED.get_or_init(|| {
		Hosted::Environment::Read::String("LAND_VINE_STREAMING").as_deref()

			== Some("1")
	})
}

use std::sync::OnceLock;
