//! # Vine::Protocol::Contract::Message: one flattened `DescriptorProto`
//!
//! ## Contract
//!
//! - `Struct`: one message flattened with its fully qualified name, fields,
//!   oneofs, nested messages, enums and map-entry flag.
//!
//! ## Limits
//!
//! - A row shape only; `Decode::Descriptor::ParseMessage::Fn` builds it.

/// One `DescriptorProto`, flattened with its fully qualified name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Struct {

	/// Message name without its package or parent prefix.
	pub Name:String,

	/// `Package.Outer.Inner` - the name a `type_name` reference carries
	/// (without its leading dot).
	pub FullName:String,

	/// Fields in declaration order.
	pub Field:Vec<Field::Struct>,

	/// Oneof names declared directly on this message.
	pub Oneofs:Vec<String>,

	/// Nested messages, decoded after this message's name is known.
	pub Nested:Vec<Struct>,

	/// Enums declared inside this message.
	pub Enums:Vec<Enumeration::Struct>,

	/// True for a synthetic map-entry message. Its name is an implementation
	/// detail of the generator, not an application type.
	pub MapEntry:bool,
}

use super::{Enumeration, Field};
