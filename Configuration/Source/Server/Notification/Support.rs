//! # Vine::Server::Notification::Actions::Support: shared notification helpers
//!
//! ## Contract
//!
//! - Declares the reusable notification helpers: `RelayToSky`,
//!   `UnregisterByHandle`, `Batch` and `Queue`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each helper owns its behaviour.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Support/Batch.rs"]
pub mod Batch;

#[path = "Support/Queue.rs"]
pub mod Queue;

#[path = "Support/RelayToSky.rs"]
pub mod RelayToSky;

#[path = "Support/UnregisterByHandle.rs"]
pub mod UnregisterByHandle;
