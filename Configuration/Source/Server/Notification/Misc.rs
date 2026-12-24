//! # Vine::Server::Notification::Misc: misc notification handlers
//!
//! ## Contract
//!
//! - Declares the remaining handlers with logic: `DebugLifecycle`,
//!   `OpenExternal`, `SecurityIncident` and `WindowShowMessage`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each handler owns its skip
//!   conditions.

pub mod DebugLifecycle;

pub mod OpenExternal;

pub mod SecurityIncident;

pub mod WindowShowMessage;
