//! # Vine::Multiplexer::Core::Codes: the synthetic and gRPC status codes
//!
//! ## Contract
//!
//! - Declares `CodeCanceled`, `CodeLocalClose`, `CodeOverloaded`,
//!   `CodeStreamClosed` and `CodeUnimplemented`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one constant.

#[path = "Codes/CodeCanceled.rs"]
pub mod CodeCanceled;

#[path = "Codes/CodeLocalClose.rs"]
pub mod CodeLocalClose;

#[path = "Codes/CodeOverloaded.rs"]
pub mod CodeOverloaded;

#[path = "Codes/CodeStreamClosed.rs"]
pub mod CodeStreamClosed;

#[path = "Codes/CodeUnimplemented.rs"]
pub mod CodeUnimplemented;
