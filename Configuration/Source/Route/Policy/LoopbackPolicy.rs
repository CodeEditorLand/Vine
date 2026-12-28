//! # Vine::Route::Policy::LoopbackPolicy: loopback preset
//!
//! ## Contract
//!
//! - `Const`: loopback policy: token required, TLS optional, loopback only.
//!
//! ## Limits
//!
//! - A preset value only.

/// Loopback policy: token required, TLS optional, loopback only.
pub const Const:Struct = Struct {

	Transport:Transport::Enum::Loopback,

	RequireToken:true,

	TLS:TLS::Enum::Optional,

	LoopbackOnly:true,
};

use super::{
	super::{TLS, Transport},
	Struct,
};
