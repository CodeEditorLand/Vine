//! # Vine::Protocol::Contract::Enumeration: one `EnumDescriptorProto`
//!
//! ## Contract
//!
//! - `Struct`: one decoded enum with its name, fully qualified name and value
//!   pairs in declaration order.
//!
//! ## Limits
//!
//! - A row shape only; `Decode::Descriptor::ParseEnumeration::Fn` builds it.

/// One `EnumDescriptorProto`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Struct {

	/// Enum name without its package or parent prefix.
	pub Name:String,

	/// Fully qualified enum name, without the leading dot.
	pub FullName:String,

	/// Value name and number pairs in declaration order.
	pub Values:Vec<(String, i32)>,
}
