//! # Client: client-side gRPC wrappers for Vine
//!
//! ## What this is
//!
//! The client-side gRPC surface embedders use to call Vine services: shutdown
//! flag, notification broadcast, pool connect/disconnect with backoff, boot
//! readiness checks, health summary, request/notification dispatch (with the
//! feature-gated streaming fast path) and `Shared` state.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `ConnectToSideCar`
//!   retries three times, `SendRequest` bounds unary calls by the default and
//!   per-call timeouts, and `MarkShutdown` refuses post-shutdown sends.
//! Schema index: this file declares its children and holds no definition of its
//! own.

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
