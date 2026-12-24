//! # Vine::Route::Policy::BridgePolicy: bridge preset
//!
//! ## Contract
//!
//! - `Const`: bridge policy: generic envelope hop on loopback.
//!
//! ## Limits
//!
//! - A preset value only.

use super::Struct;

use super::super::TLS;

use super::super::Transport;

/// Bridge policy: generic envelope hop on loopback.
pub const Const:Struct = Struct {
	Transport:Transport::Enum::Bridge,

	RequireToken:true,

	TLS:TLS::Enum::Optional,

	LoopbackOnly:true,
};
