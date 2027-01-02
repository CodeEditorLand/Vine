//! # Vine::Multiplexer::Core::Support: stream helpers
//!
//! ## Contract
//!
//! - Declares `DecodeResponse`, `ReadPump`, `SendErrorResponse` and
//!   `WaitForCancel`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one helper.

#[path = "Support/DecodeResponse.rs"]
pub mod DecodeResponse;

#[path = "Support/ReadPump.rs"]
pub mod ReadPump;

#[path = "Support/SendErrorResponse.rs"]
pub mod SendErrorResponse;

#[path = "Support/WaitForCancel.rs"]
pub mod WaitForCancel;
