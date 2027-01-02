//! # Vine::Server::Notification::UI::Output::OutputChannelCoalesce::Limit::Const: byte ceiling
//!
//! ## Contract
//!
//! - `Const`: `64 * 1024` bytes; the buffered-byte ceiling per `(owner,
//!   channel)` before `Drain` flushes immediately.
//!
//! ## Limits
//!
//! - Measures UTF-8 bytes of the concatenated text only.

/// Maximum buffered bytes per channel before a flush is forced.
pub(crate) const Const: usize = 64 * 1024;
