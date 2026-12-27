//! # Client::Dispatch: request/notification dispatch and broadcast
//!
//! ## Contract
//!
//! - Declares the dispatch modules: `PublishNotification`, `SendNotification`,
//!   `SendRequest`, `StreamingEnabled` and `SubscribeNotifications`.
//! - `MUST NOT` hold a definition of its own; every item lives in a child
//!   module.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its behaviour.

pub mod PublishNotification;

pub mod SendNotification;

pub mod SendRequest;

pub mod StreamingEnabled;

pub mod SubscribeNotifications;
