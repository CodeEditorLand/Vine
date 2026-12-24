//! # Client::State::Shared::Operations: operations over shared client state
//!
//! ## Contract
//!
//! - Declares the shared-state operations: `ConnectionGeneration`,
//!   `NextGeneration`, `RecordSideCarFailure`, `ReportNotificationLag`,
//!   `UpdateSideCarActivity` and `ValidateMessageSize`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its behaviour.

pub mod ConnectionGeneration;

pub mod NextGeneration;

pub mod RecordSideCarFailure;

pub mod ReportNotificationLag;

pub mod UpdateSideCarActivity;

pub mod ValidateMessageSize;
