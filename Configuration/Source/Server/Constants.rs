//! # Vine::Server::Constants: default configuration constants
//!
//! ## Contract
//!
//! - The one table of defaults every Vine bind site shares: Mountain / Cocoon /
//!   Air ports, max connections, connection timeout and the 4 MB message-size
//!   cap, all views of `crate::Policy`.
//! - `MUST` stay a view: changing a value in `Policy` changes it here.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `SpawnBindTask::Bind::Fn` applies
//!   these `MaxConnections::Const` and `ConnectionTimeout::Const` views through
//!   `ConnectionLimit::Limit::Fn`; `MaxMessageSize::Const` is applied by the
//!   bind site on every service wrapper (tonic has no router-wide message-size
//!   setting).
//!
//! Because: the defaults are declared once so every bind site reads the same
//! values.

pub mod ConnectionTimeout;

pub mod DefaultAirPort;

pub mod DefaultCocoonPort;

pub mod DefaultMountainPort;

pub mod MaxConnections;

pub mod MaxMessageSize;
