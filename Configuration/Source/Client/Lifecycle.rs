//! # Client::Lifecycle: shutdown flag and broadcast subscriber count
//!
//! ## Contract
//!
//! - Declares the lifecycle modules: `IsShuttingDown`, `MarkShutdown` and
//!   `SubscriberCount`.
//! - `MUST NOT` hold a definition of its own; every item lives in a child
//!   module.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its behaviour.

pub mod IsShuttingDown;

pub mod MarkShutdown;

pub mod SubscriberCount;
