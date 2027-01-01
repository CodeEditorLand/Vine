//! # Vine::Server::Constants::MaxMessageSize: message-size cap
//!
//! ## Contract
//!
//! - `Const`: default message size limit (4 MB).
//!
//! ## Limits
//!
//! - A view of `Policy::Transport::MaxMessageBytes::Const`.

/// Default message size limit (4 MB).
///
/// A view of [`crate::Policy::Transport::MaxMessageBytes::Const`]. Apply this
/// to every service wrapper via `.max_decoding_message_size()` /
/// `.max_encoding_message_size()` before `add_service` so unary calls fail
/// fast for oversized payloads.
pub const Const: usize = crate::Policy::Transport::MaxMessageBytes::Const;
