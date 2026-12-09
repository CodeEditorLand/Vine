//! # Shared::Message: the message-size ceiling
//!
//! ## What this is
//!
//! The largest payload `ValidateMessageSize` accepts: 4 MB, matching tonic's
//! own default.
//!
//! ## What it refuses
//!
//! - An oversize frame: rejected before the codec round-trip, so an oversized
//!   payload fails fast instead of paying for serialisation.

pub const Const:usize = crate::Policy::MaxMessageBytes;
