//! # Vine::Protocol::Contract::Message: one flattened `DescriptorProto`
//!
//! ## Contract
//!
//! - `ContractMessageRow`: body of one message flattened with its fully
//!   qualified name, fields, oneofs, nested messages, enums and map-entry flag;
//!   `MessageKind`/ `MessageRow` are the canonical Container row.
//!
//! ## Limits
//!
//! - A row shape only; `Protocol::Decode::Descriptor::Messages::ParseMessage::Fn` builds it.

/// Body of one `DescriptorProto` Container row, flattened with its fully
/// qualified name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContractMessageRow {
	/// Message name without its package or parent prefix.
	pub Name: String,

	/// `Package.Outer.Inner` - the name a `type_name` reference carries
	/// (without its leading dot).
	pub FullName: String,

	/// Fields in declaration order.
	pub Field: Vec<FieldRow>,

	/// Oneof names declared directly on this message.
	pub Oneofs: Vec<String>,

	/// Nested messages, decoded after this message's name is known.
	pub Nested: Vec<MessageRow>,

	/// Enums declared inside this message.
	pub Enums: Vec<EnumerationRow>,

	/// True for a synthetic map-entry message. Its name is an implementation
	/// detail of the generator, not an application type.
	pub MapEntry: bool,
}

// Kind subject for one decoded message descriptor.
// Kind subject for one message row.
Common::Define_Container_Kind!(
	MessageKind,
	"VineMessage",
	ContractMessageRow,
	Columns =
		["Name", "FullName", "Field", "Oneofs", "Nested", "Enums", "MapEntry"]
);

/// Canonical Container row for one decoded message descriptor.
pub type MessageRow = Common::Notice::Container<MessageKind>;

use super::{Enumeration::EnumerationRow, Field::FieldRow};
