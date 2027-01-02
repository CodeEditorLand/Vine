//! # Vine::Server::Notification::UI::Progress: progress notification handlers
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

#[path = "Progress/ProgressEnd.rs"]
pub mod ProgressEnd;

#[path = "Progress/ProgressReport.rs"]
pub mod ProgressReport;

#[path = "Progress/ProgressStart.rs"]
pub mod ProgressStart;
