//! # Client::State::Shared::Limits::Default: the default RPC timeout
//!
//! ## Contract
//!
//! - `Const: u64 = crate::Policy::Transport::RequestTimeoutMs::Const`: timeout
//!   in milliseconds used by `Client::Dispatch::SendRequest::Cancellable::Fn` when the caller
//!   passes `0`.
//! - `MUST NOT` treat `0` as "no timeout"; the `if TimeoutMilliseconds > 0`
//!   branch selects this value.
//!
//! ## Limits
//!
//! - Nothing at this level: one constant;
//!   `Policy::Transport::RequestTimeoutMs::Const` owns the value.
//!
//! Implementation detail: `Const` is read by the send paths alone.

/// Default request timeout in milliseconds.
pub const Const: u64 = crate::Policy::Transport::RequestTimeoutMs::Const;
