//! # Vine::Protocol::Contract::Field: one `FieldDescriptorProto`
//!
//! ## Contract
//!
//! - `ContractField`: body of one decoded field with its name, JSON name,
//!   number, label, type, resolved type name, oneof index and proto3-optional
//!   flag; `FieldKind`/`FieldRow` are the canonical Container row.
//!
//! ## Limits
//!
//! - A row shape only; `Protocol::Decode::Descriptor::Messages::ParseField::Fn` builds it.

/// Body of one `FieldDescriptorProto` Container row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContractField {
	/// Field name as declared in the `.proto`.
	pub Name: String,

	/// JSON/camelCase name the compiler emitted.
	pub JSONName: String,

	/// Field number (tag) from the schema.
	pub Number: u32,

	/// 1 optional, 2 required, 3 repeated.
	pub Label: u32,

	/// The `FieldDescriptorProto.Type` number (1 double ... 14 enum, 18
	/// bytes).
	pub Type: u32,

	/// Resolved message/enum name for a message or enum field, else empty.
	pub TypeName: String,

	/// Index into the enclosing message's `Oneofs`, when the field belongs to
	/// one.
	pub OneofIndex: Option<u32>,

	/// True for a `proto3` `optional` field.
	pub Proto3Optional: bool,
}

// Kind subject for one decoded field descriptor.
// Kind subject for one field row.
Common::Define_Container_Kind!(
	FieldKind,
	"VineField",
	ContractField,
	Columns = [
		"Name",
		"JSONName",
		"Number",
		"Label",
		"Type",
		"TypeName",
		"OneofIndex",
		"Proto3Optional"
	]
);

/// Canonical Container row for one decoded field descriptor.
pub type FieldRow = Common::Notice::Container<FieldKind>;

#[cfg(test)]
pub mod TypeName;
