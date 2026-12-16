//! # Shared::Default: the default RPC timeout
//!
//! ## What this is
//!
//! The timeout a call uses when the caller passes `0` milliseconds.
//!
//! ## What it refuses
//!
//! - An unbounded wait: `0` means this value, never "no timeout".
//!
//! Implementation detail: `Const` is read by the send paths alone.

pub const Const:u64 = crate::Policy::RequestTimeoutMs;
