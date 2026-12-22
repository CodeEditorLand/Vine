//! # Vine::Server: gRPC scaffolding shared by every embedder
//!
//! ## Contract
//!
//! - Declares the server-side gRPC scaffolding every embedder hosting a Vine
//!   service shares (Mountain, Air, extension-host services): `Constants`,
//!   `ConnectionLimit`, `ValidateSocketAddress`, `SpawnBindTask`,
//!   `SpawnBindTaskWithShutdown` and the `Notification` handlers; concrete
//!   services stay in their owning crate.
//!
//! ## Limits
//!
//! - Nothing at this level: it is a declaration file; `ValidateSocketAddress`
//!   and the bind helpers own pre-flight and bind failures.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Constants;

pub mod ConnectionLimit;

pub mod Notification;

pub mod Security;

pub mod SpawnBindTask;

pub mod SpawnBindTaskWithShutdown;

pub mod ValidateSocketAddress;
