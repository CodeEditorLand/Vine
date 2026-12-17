//! # Vine::Server::Notification::Support: shared notification helpers
//!
//! ## What this is
//!
//! Reusable helpers shared by multiple notification atoms: `RelayToSky::Fn`
//! (emit to renderer + dev log), `UnregisterByHandle` (provider
//! unregistration) and `Batch`; it holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; each helper owns its
//!   behaviour.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Batch;

pub mod RelayToSky;

pub mod UnregisterByHandle;
