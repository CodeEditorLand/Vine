//! # Client::State::Shared: shared client state and operations
//!
//! ## Contract
//!
//! - Holds the connection pool `Client::State::Shared::Registry::SideCarClients::Const`,
//!   per-connection metadata `Client::State::Shared::Registry::ConnectionMetadataMap::Const` and the
//!   notification broadcast `Client::State::Shared::Registry::NotificationBroadcast::Const`, plus the
//!   operations over them in `Operations`.
//! - `RecordSideCarFailure` evicts the pooled client when `FailureCount`
//!   reaches `Limits::Attempt::Const`, and ignores a stale generation;
//!   `UpdateSideCarActivity` resets the counter and marks the connection
//!   healthy only for the matching generation.
//! - Refuses an oversized payload in `Operations::ValidateMessageSize::Fn` with
//!   `VineError::MessageTooLarge` (`Result`).
//!
//! ## Limits
//!
//! - Does not bound map growth: entries are removed only by
//!   `DisconnectFromSideCar` and eviction, and `ReportNotificationLag` only
//!   logs.

pub mod Contract;

pub mod Limits;

pub mod Notify;

pub mod Operations;

pub mod Registry;

pub mod Retry;

pub mod Shutdown;

#[cfg(test)]
mod Test;
