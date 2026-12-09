//! # Vine::Server::Notification::Support
//!
//! Reusable helpers shared by multiple notification atoms.
//!
//! - [`RelayToSky::Fn`] — collapse the `host.EmitToRenderer(SkyEvent,
//!   Parameter); dev_log!(tag, line);` pair that ~25% of the notification atoms
//!   use into a one-liner call.
//! - [`UnregisterByHandle::UnregisterByHandle`] — provider-unregistration
//!   helper shared by the five `unregister_*` atoms.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Batch;

pub mod RelayToSky;

pub mod UnregisterByHandle;
