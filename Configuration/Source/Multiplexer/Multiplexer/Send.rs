//! # Vine::Multiplexer::Core::Multiplexer::Send: notifications and requests
//!
//! ## Contract
//!
//! - Declares `Cancel`, `Notify`, `Request` and `SendCancel`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one method.

#[path = "Send/Cancel.rs"]
pub mod Cancel;

#[path = "Send/Notify.rs"]
pub mod Notify;

#[path = "Send/Request.rs"]
pub mod Request;

#[path = "Send/SendCancel.rs"]
pub mod SendCancel;
