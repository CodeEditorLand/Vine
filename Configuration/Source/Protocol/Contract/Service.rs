//! # Vine::Protocol::Contract::Service: one `ServiceDescriptorProto`
//!
//! ## Contract
//!
//! - `Struct`: one decoded service with its name and methods in declaration
//!   order.
//!
//! ## Limits
//!
//! - A row shape only; `Decode::Descriptor::ParseService::Fn` builds it.

/// One `ServiceDescriptorProto`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Struct {

	/// Service name.
	pub Name:String,

	/// Methods in declaration order.
	pub Methods:Vec<Method::Struct>,
}

use super::Method;
