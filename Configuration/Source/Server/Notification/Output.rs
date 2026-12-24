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

pub mod OutputAppendLine;

pub mod OutputChannelAppend;

pub mod OutputChannelCoalesce;

pub mod OutputChannelHide;

pub mod OutputChannelReplace;

pub mod OutputReplace;
