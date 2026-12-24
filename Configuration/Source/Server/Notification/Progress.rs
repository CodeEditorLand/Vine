//! # Vine::Server::Notification::Progress: progress notification handlers
//!
//! ## Contract
//!
//! - Declares the progress handlers: `ProgressEnd`, `ProgressReport` and
//!   `ProgressStart`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each handler owns its skip
//!   conditions.

pub mod ProgressEnd;

pub mod ProgressReport;

pub mod ProgressStart;
