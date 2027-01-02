//! # Vine::Multiplexer::Core::Multiplexer::Lifecycle: open and close
//!
//! ## Contract
//!
//! - Declares `Close`, `CloseAll`, `DeregisterIf`, `IsClosed` and `Open`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one method.

#[path = "Lifecycle/Close.rs"]
pub mod Close;

#[path = "Lifecycle/CloseAll.rs"]
pub mod CloseAll;

#[path = "Lifecycle/DeregisterIf.rs"]
pub mod DeregisterIf;

#[path = "Lifecycle/IsClosed.rs"]
pub mod IsClosed;

#[path = "Lifecycle/Open.rs"]
pub mod Open;
