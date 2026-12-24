//! # Vine::Server::Notification::Actions: command, language, SCM, support and terminal handlers
//!
//! Router for the command, language, misc, SCM, support and terminal children;
//! each child owns its skip conditions.

#[path = "Command.rs"]
pub mod Command;

#[path = "Language.rs"]
pub mod Language;

#[path = "Misc.rs"]
pub mod Misc;

#[path = "SCM.rs"]
pub mod SCM;

#[path = "Support.rs"]
pub mod Support;

#[path = "Terminal.rs"]
pub mod Terminal;
