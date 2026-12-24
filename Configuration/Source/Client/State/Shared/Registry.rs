//! # Client::State::Shared::Registry: process-wide client registries
//!
//! ## Contract
//!
//! - Declares the shared registries and their row shape: `ConnectionMetadata`,
//!   `ConnectionMetadataMap`, `NotificationBroadcast` and `SideCarClients`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one item.

pub mod ConnectionMetadata;

pub mod ConnectionMetadataMap;

pub mod NotificationBroadcast;

pub mod SideCarClients;
