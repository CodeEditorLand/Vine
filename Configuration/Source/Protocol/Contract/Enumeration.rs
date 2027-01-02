//! # Vine::Protocol::Contract::Enumeration: one `EnumDescriptorProto`
//!
//! ## Contract
//!
//! - `ContractEnumeration`: body of one decoded enum with its name, fully
//!   qualified name and value pairs in declaration order;
//!   `EnumerationKind`/`EnumerationRow` are the canonical Container row.
//!
//! ## Limits
//!
//! - A row shape only; `Protocol::Decode::Descriptor::Enums::ParseEnumeration::Fn` builds it.

/// Body of one `EnumDescriptorProto` Container row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContractEnumeration {
	/// Enum name without its package or parent prefix.
	pub Name: String,

	/// Fully qualified enum name, without the leading dot.
	pub FullName: String,

	/// Value name and number pairs in declaration order.
	pub Values: Vec<(String, i32)>,
}

// Kind subject for one decoded enum descriptor.
// Kind subject for one enumeration row.
Common::Define_Container_Kind!(
	EnumerationKind,
	"VineEnumeration",
	ContractEnumeration,
	Columns = ["Name", "FullName", "Values"]
);

/// Canonical Container row for one decoded enum descriptor.
pub type EnumerationRow = Common::Notice::Container<EnumerationKind>;
