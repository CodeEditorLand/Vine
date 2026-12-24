//! # Vine::Multiplexer::Multiplexer::Send: notifications and requests
//!
//! ## Contract
//!
//! - Declares `Cancel`, `Notify`, `Request` and `SendCancel`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one method.

pub mod Cancel;

pub mod Notify;

pub mod Request;

pub mod SendCancel;
