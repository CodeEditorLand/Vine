//! # Vine::Multiplexer::Multiplexer::Access: state accessors
//!
//! ## Contract
//!
//! - Declares `AllocateIdentifier`, `PendingCount` and
//!   `SideCarIdentifierBorrow`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one method.

pub mod AllocateIdentifier;

pub mod PendingCount;

pub mod SideCarIdentifierBorrow;
