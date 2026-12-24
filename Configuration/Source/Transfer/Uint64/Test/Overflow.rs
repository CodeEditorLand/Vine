//! # Vine::Transfer::Uint64::Test::Overflow: values above `u64::MAX` are refused
//!
//! ## Contract
//!
//! - `Schema index`: declares `AboveU64IsRefused`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

mod AboveU64IsRefused;
