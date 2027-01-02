//! # Vine::Server::Notification::UI::Output::OutputChannelCoalesce::Limit: the forced-flush ceiling
//!
//! ## Contract
//!
//! - `Const::Const`: `64 * 1024` bytes; the buffered-byte ceiling per `(owner,
//!   channel)` before `Drain` flushes immediately.
//! - `Queue::Const`: `1024` pending appends; the bounded capacity of the
//!   coalescing mpsc queue before `Submit` reports
//!   `Outcome::OutputChannelCoalesceOutcomeEnum::Full` and the caller emits
//!   inline.
//!
//! ## Limits
//!
//! - Measures UTF-8 bytes of the concatenated text only, not JSON framing or
//!   event overhead.
//!
//! Because: caps memory for any channel emitting unbounded text - a build
//! extension piping `cargo build` stdout - before the timer would fire.

#[path = "Limit/Const.rs"]
pub mod Const;

#[path = "Limit/Queue.rs"]
pub mod Queue;
