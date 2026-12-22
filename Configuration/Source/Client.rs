//! # Client: client-side gRPC wrappers for Vine
//!
//! ## Contract
//!
//! - Declares the client modules: shutdown flag, notification broadcast, pool
//!   connect/disconnect with backoff, boot readiness checks, health summary,
//!   request/notification dispatch and `Shared` state.
//! - `MUST NOT` hold a definition of its own; every item lives in a child
//!   module.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `ConnectToSideCar` retries within
//!   a budget (each attempt bounded by what remains), `SendRequest` bounds
//!   unary calls by a timeout, and `MarkShutdown` makes post-shutdown sends
//!   fail.

pub mod CheckSideCarHealth;

pub mod ConnectToSideCar;

pub mod DisconnectFromSideCar;

pub mod Endpoint;

pub mod IsClientConnected;

pub mod IsShuttingDown;

pub mod MarkShutdown;

pub mod NotificationFrame;

pub mod SendNotification;

pub mod SendRequest;

pub mod SubscribeNotifications;

pub mod SubscriberCount;

pub mod TryConnectSingle;

pub mod WaitForClientConnection;

pub(crate) mod PublishNotification;

pub mod Shared;
