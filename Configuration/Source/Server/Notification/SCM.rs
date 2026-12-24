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

#[path = "SCM/RegisterSCMProvider.rs"]
pub mod RegisterSCMProvider;

#[path = "SCM/RegisterSCMResourceGroup.rs"]
pub mod RegisterSCMResourceGroup;

#[path = "SCM/UnregisterSCMProvider.rs"]
pub mod UnregisterSCMProvider;

#[path = "SCM/UpdateSCMGroup.rs"]
pub mod UpdateSCMGroup;
