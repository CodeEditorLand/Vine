//! # Vine::Server::Notification::Output: output notification handlers
//!
//! ## Contract
//!
//! - Declares the output handlers: `OutputAppendLine`, `OutputChannelAppend`,
//!   `OutputChannelCoalesce`, `OutputChannelHide`, `OutputChannelReplace` and
//!   `OutputReplace`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each handler owns its skip
//!   conditions.

#[path = "Output/OutputAppendLine.rs"]
pub mod OutputAppendLine;

#[path = "Output/OutputChannelAppend.rs"]
pub mod OutputChannelAppend;

#[path = "Output/OutputChannelCoalesce.rs"]
pub mod OutputChannelCoalesce;

#[path = "Output/OutputChannelHide.rs"]
pub mod OutputChannelHide;

#[path = "Output/OutputChannelReplace.rs"]
pub mod OutputChannelReplace;

#[path = "Output/OutputReplace.rs"]
pub mod OutputReplace;
