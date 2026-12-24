//! # Vine::Server::Notification::SCM: source-control notification handlers
//!
//! ## Contract
//!
//! - Declares the SCM handlers: `RegisterSCMProvider`,
//!   `RegisterSCMResourceGroup`, `UnregisterSCMProvider` and `UpdateSCMGroup`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each handler owns its skip
//!   conditions.

pub mod RegisterSCMProvider;

pub mod RegisterSCMResourceGroup;

pub mod UnregisterSCMProvider;

pub mod UpdateSCMGroup;
