//! # Vine::Protocol::Contract::Method: one `MethodDescriptorProto`
//!
//! ## Contract
//!
//! - `Struct`: one decoded method with its name, input/output types and
//!   streaming flags.
//!
//! ## Limits
//!
//! - A row shape only; `Decode::Descriptor::ParseMethod::Fn` builds it.

/// One `MethodDescriptorProto`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Struct {

	/// Method name.
	pub Name:String,

	/// Fully qualified input message, without the leading dot.
	pub InputType:String,

	/// Fully qualified output message, without the leading dot.
	pub OutputType:String,

	/// True when the client streams requests.
	pub ClientStreaming:bool,

	/// True when the server streams responses.
	pub ServerStreaming:bool,
}
