//! # Vine::Server::Notification::UI::Output: output notification handlers
//!
//! ## Contract
//!
//! - Declares the output handlers: `OutputAppendLine`, `OutputChannelAppend`,
//!   `OutputChannelCoalesce`, `OutputChannelHide`, `OutputChannelReplace` and
//!   `OutputReplace`, plus `OutputChannelFamily` for the git-family channel
//!   classification shared by the append and coalesced-flush dev-log tags.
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

#[path = "Output/OutputChannelFamily.rs"]
pub mod OutputChannelFamily;

#[path = "Output/OutputChannelHide.rs"]
pub mod OutputChannelHide;

#[path = "Output/OutputChannelReplace.rs"]
pub mod OutputChannelReplace;

#[path = "Output/OutputReplace.rs"]
pub mod OutputReplace;
