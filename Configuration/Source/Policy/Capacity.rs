//! # Vine::Policy::Capacity: queue, pending and connection ceilings
//!
//! ## Contract
//!
//! - Declares `SinkCapacity`, `MaxPendingRequests`, `MaxReverseTasks` and
//!   `MaxConnections`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the values.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod MaxConnections;

pub mod MaxPendingRequests;

pub mod MaxReverseTasks;

pub mod SinkCapacity;
