//! # Vine::Server::Notification::UI::Output::OutputChannelCoalesce::Disabled: the opt-out switch
//!
//! ## Contract
//!
//! - `Fn() -> bool`: `true` when the `OutputCoalesce` environment variable is
//!   `"0"` or `"false"`, `false` otherwise.
//! - `MUST` make `OutputChannelCoalesce::Submit::Fn` return
//!   `Outcome::OutputChannelCoalesceOutcomeEnum::Disabled` and
//!   `OutputChannelCoalesce::Fn` return `false`, so the caller flushes inline.
//!
//! ## Limits
//!
//! - Reads the environment on every call; does not cache, and recognises no
//!   other spelling (for example `off`, `no` or `FALSE`).

/// Returns `true` when `OutputCoalesce` is set to `"0"` or `"false"`.
pub(crate) fn Fn() -> bool {
	matches!(
		Hosted::Environment::Read::String("OutputCoalesce").as_deref(),
		Some("0") | Some("false")
	)
}
