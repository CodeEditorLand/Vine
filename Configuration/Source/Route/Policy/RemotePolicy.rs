//! # Vine::Route::Policy::RemotePolicy: remote preset
//!
//! ## Contract
//!
//! - `Const`: remote policy: non-loopback gRPC with token and TLS required.
//!
//! ## Limits
//!
//! - A preset value only.

use super::Struct;

use super::super::TLS;

use super::super::Transport;

/// Remote policy: non-loopback gRPC with token and TLS required.
pub const Const:Struct = Struct {
	Transport:Transport::Enum::Remote,

	RequireToken:true,

	TLS:TLS::Enum::Required,

	LoopbackOnly:false,
};
