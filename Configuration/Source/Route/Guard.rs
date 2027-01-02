//! # Vine::Route::Security::Guard: bind and peer policy guards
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

#[path = "Guard/Allows_Bind.rs"]
pub mod Allows_Bind;

#[path = "Guard/Allows_Peer.rs"]
pub mod Allows_Peer;

#[path = "Guard/Assert_Bind.rs"]
pub mod Assert_Bind;

#[path = "Guard/Require_TLS.rs"]
pub mod Require_TLS;
