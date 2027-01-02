//! # Vine::Server::Notification::Actions::Misc: misc notification handlers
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

#[path = "Misc/DebugLifecycle.rs"]
pub mod DebugLifecycle;

#[path = "Misc/OpenExternal.rs"]
pub mod OpenExternal;

#[path = "Misc/SecurityIncident.rs"]
pub mod SecurityIncident;

#[path = "Misc/WindowShowMessage.rs"]
pub mod WindowShowMessage;
