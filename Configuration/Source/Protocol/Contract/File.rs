//! # Vine::Protocol::Contract::File: one `FileDescriptorProto`
//!
//! ## Contract
//!
//! - `Struct`: one decoded file with its name, package, syntax, top-level
//!   messages, enums and services.
//!
//! ## Limits
//!
//! - A row shape only; `Decode::Descriptor::ParseFile::Fn` builds it.

/// One `FileDescriptorProto`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Struct {

	/// File name as the compiler recorded it.
	pub Name:String,

	/// Protobuf package, e.g. `Vine`.
	pub Package:String,

	/// Syntax declaration, e.g. `proto3`.
	pub Syntax:String,

	/// Top-level messages in declaration order.
	pub Messages:Vec<Message::Struct>,

	/// Top-level enums in declaration order.
	pub Enums:Vec<Enumeration::Struct>,

	/// Services declared in this file.
	pub Services:Vec<Service::Struct>,
}

use super::{Enumeration, Message, Service};
