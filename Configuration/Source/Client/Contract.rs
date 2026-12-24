//! # Client::Contract: client-side value types
//!
//! ## Contract
//!
//! - Declares the client contract modules: `Endpoint` and `NotificationFrame`.
//! - `MUST NOT` hold a definition of its own; every item lives in a child
//!   module.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its behaviour.

pub mod Endpoint;

pub mod NotificationFrame;
