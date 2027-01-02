//! # Vine::Protocol::Contract::Method: one `MethodDescriptorProto`
//!
//! ## Contract
//!
//! - `ContractMethod`: body of one decoded method with its name, input/output
//!   types and streaming flags; `MethodKind`/`MethodRow` are the canonical
//!   Container row.
//!
//! ## Limits
//!
//! - A row shape only; `Protocol::Decode::Descriptor::Messages::ParseMethod::Fn` builds it.

/// Body of one `MethodDescriptorProto` Container row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContractMethod {
	/// Method name.
	pub Name: String,

	/// Fully qualified input message, without the leading dot.
	pub InputType: String,

	/// Fully qualified output message, without the leading dot.
	pub OutputType: String,

	/// True when the client streams requests.
	pub ClientStreaming: bool,

	/// True when the server streams responses.
	pub ServerStreaming: bool,
}

// Kind subject for one decoded method descriptor.
// Kind subject for one method row.
Common::Define_Container_Kind!(
	MethodKind,
	"VineMethod",
	ContractMethod,
	Columns = [
		"Name",
		"InputType",
		"OutputType",
		"ClientStreaming",
		"ServerStreaming"
	]
);

/// Canonical Container row for one decoded method descriptor.
pub type MethodRow = Common::Notice::Container<MethodKind>;
