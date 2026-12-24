//! # Vine::Policy::Transport: transport timeouts and message ceiling
//!
//! ## Contract
//!
//! - Declares `RequestTimeoutMs`, `MaxMessageBytes`, `ConnectBudget` and
//!   `ConnectionTimeout`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the values.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ConnectBudget;

pub mod ConnectionTimeout;

pub mod MaxMessageBytes;

pub mod RequestTimeoutMs;
