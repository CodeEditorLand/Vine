//! # Client::State::Shared::Limits::Attempt: the retry budget
//!
//! ## Contract
//!
//! - `Const: usize = 10`: consecutive failures that evict a pooled client and
//!   the maximum number of connect attempts.
//! - `MUST NOT` allow an unbounded retry: `RecordSideCarFailure` evicts at this
//!   count and `ConnectToSideCar` stops after this many attempts (`>=`
//!   comparison, `for` bound).
//!
//! ## Limits
//!
//! - Does not guarantee a reconnect succeeds within the connect budget; it only
//!   bounds the attempt count.

/// Consecutive failures before eviction and the maximum connect attempts.
pub const Const: usize = 10;
