//! # Vine::Protocol::Contract::Field: one `FieldDescriptorProto`
//!
//! ## Contract
//!
//! - `Struct`: one decoded field with its name, JSON name, number, label, type,
//!   resolved type name, oneof index and proto3-optional flag.
//!
//! ## Limits
//!
//! - A row shape only; `Decode::Descriptor::ParseField::Fn` builds it.

/// One `FieldDescriptorProto`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Struct {

	/// Field name as declared in the `.proto`.
	pub Name:String,

	/// JSON/camelCase name the compiler emitted.
	pub JSONName:String,

	/// Field number (tag) from the schema.
	pub Number:u32,

	/// 1 optional, 2 required, 3 repeated.
	pub Label:u32,

	/// The `FieldDescriptorProto.Type` number (1 double ... 14 enum, 18
	/// bytes).
	pub Type:u32,

	/// Resolved message/enum name for a message or enum field, else empty.
	pub TypeName:String,

	/// Index into the enclosing message's `Oneofs`, when the field belongs to
	/// one.
	pub OneofIndex:Option<u32>,

	/// True for a `proto3` `optional` field.
	pub Proto3Optional:bool,
}

#[cfg(test)]
pub mod TypeName;
