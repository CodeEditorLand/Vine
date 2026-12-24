//! # Client: client-side gRPC wrappers for Vine
//!
//! ## Contract
//!
//! - Declares the client categories: `Connection` (pool connect/disconnect with
//!   backoff, boot readiness checks, health summary), `Lifecycle` (shutdown
//!   flag and subscriber count), `Dispatch` (request/notification dispatch and
//!   the notification broadcast), `Contract` (endpoint and notification frame
//!   types) and `State` (shared client state).
//! - `MUST NOT` hold a definition of its own; every item lives in a child
//!   module.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `ConnectToSideCar` retries within
//!   a budget (each attempt bounded by what remains), `SendRequest` bounds
//!   unary calls by a timeout, and `MarkShutdown` makes post-shutdown sends
//!   fail.

pub mod Connection;

pub mod Contract;

pub mod Dispatch;

pub mod Lifecycle;

pub mod State;
