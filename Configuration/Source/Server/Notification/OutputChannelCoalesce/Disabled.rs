//! # OutputChannelCoalesce::Disabled: the opt-out switch
//!
//! ## What this is
//!
//! Whether coalescing is switched off by `OutputCoalesce=0` / `=false`.
//!
//! ## What it refuses
//!
//! - A silent bypass: a disabled coalescer makes the caller flush inline, which
//!   `TryEnqueue` reports by returning `false`.

pub(crate) fn Fn() -> bool {

	matches!(std::env::var("OutputCoalesce").as_deref(), Ok("0") | Ok("false"))
}
