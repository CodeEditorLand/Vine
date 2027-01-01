//! # Client::State::Shared::Limits::Message: the message-size ceiling
//!
//! ## Contract
//!
//! - `Const: usize = crate::Policy::Transport::MaxMessageBytes::Const`: the
//!   largest payload `ValidateMessageSize` accepts.
//! - Refuses an oversized payload before the codec round-trip with
//!   `VineError::MessageTooLarge` (`Result` in `ValidateMessageSize`).
//!
//! ## Limits
//!
//! - Does not guarantee the peer accepts the same limit;
//!   `Policy::Transport::MaxMessageBytes::Const` owns the value.

/// Maximum payload size in bytes.
pub const Const: usize = crate::Policy::Transport::MaxMessageBytes::Const;
