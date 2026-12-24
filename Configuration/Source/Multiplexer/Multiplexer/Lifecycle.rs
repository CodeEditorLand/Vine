//! # Vine::Multiplexer::Multiplexer::Lifecycle: open and close
//!
//! ## Contract
//!
//! - Declares `Close`, `CloseAll`, `DeregisterIf`, `IsClosed` and `Open`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one method.

pub mod Close;

pub mod CloseAll;

pub mod DeregisterIf;

pub mod IsClosed;

pub mod Open;
