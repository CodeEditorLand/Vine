//! # Vine::Multiplexer::Codes: the synthetic and gRPC status codes
//!
//! ## Contract
//!
//! - Declares `CodeCanceled`, `CodeLocalClose`, `CodeOverloaded`,
//!   `CodeStreamClosed` and `CodeUnimplemented`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one constant.

pub mod CodeCanceled;

pub mod CodeLocalClose;

pub mod CodeOverloaded;

pub mod CodeStreamClosed;

pub mod CodeUnimplemented;
