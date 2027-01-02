//! # Vine::Multiplexer::Core::Multiplexer::Access: state accessors
//!
//! ## Contract
//!
//! - Declares `AllocateIdentifier`, `PendingCount` and
//!   `SideCarIdentifierBorrow`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one method.

#[path = "Access/AllocateIdentifier.rs"]
pub mod AllocateIdentifier;

#[path = "Access/PendingCount.rs"]
pub mod PendingCount;

#[path = "Access/SideCarIdentifierBorrow.rs"]
pub mod SideCarIdentifierBorrow;
