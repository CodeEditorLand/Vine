//! # Vine::Route::Policy::DisabledPolicy: disabled preset
//!
//! ## Contract
//!
//! - `Const`: disabled policy: Vine gRPC is not in the route path.
//!
//! ## Limits
//!
//! - A preset value only.

/// Disabled policy: Vine gRPC is not in the route path.
pub const Const:Struct = Struct {
	Transport:Transport::Enum::Disabled,

	RequireToken:true,

	TLS:TLS::Enum::Optional,

	LoopbackOnly:true,
};

use super::Struct;

use super::super::TLS;

use super::super::Transport;
