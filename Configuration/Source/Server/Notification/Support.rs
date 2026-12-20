//! # Vine::Server::Notification::Support: shared notification helpers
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

pub mod Batch;

pub mod Queue;

pub mod RelayToSky;

pub mod UnregisterByHandle;
