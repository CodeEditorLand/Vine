//! # Vine::Route::Guard: bind and peer policy guards
//!
//! ## Contract
//!
//! - Declares `Allows_Bind`, `Allows_Peer`, `Assert_Bind` and `Require_TLS`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the guards.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Allows_Bind;

pub mod Allows_Peer;

pub mod Assert_Bind;

pub mod Require_TLS;
