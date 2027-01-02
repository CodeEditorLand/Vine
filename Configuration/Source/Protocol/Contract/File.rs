//! # Vine::Protocol::Contract::File: one `FileDescriptorProto`
//!
//! ## Contract
//!
//! - `ContractFile`: body of one decoded file with its name, package, syntax,
//!   top-level messages, enums and services; `FileKind`/`FileRow` are the
//!   canonical Container row.
//!
//! ## Limits
//!
//! - A row shape only; `Protocol::Decode::Descriptor::Messages::ParseFile::Fn` builds it.

/// Body of one `FileDescriptorProto` Container row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContractFile {
	/// File name as the compiler recorded it.
	pub Name: String,

	/// Protobuf package, e.g. `Vine`.
	pub Package: String,

	/// Syntax declaration, e.g. `proto3`.
	pub Syntax: String,

	/// Top-level messages in declaration order.
	pub Messages: Vec<MessageRow>,

	/// Top-level enums in declaration order.
	pub Enums: Vec<EnumerationRow>,

	/// Services declared in this file.
	pub Services: Vec<ServiceRow>,
}

// Kind subject for one decoded file descriptor.
// Kind subject for one file row.
Common::Define_Container_Kind!(
	FileKind,
	"VineFile",
	ContractFile,
	Columns = ["Name", "Package", "Syntax", "Messages", "Enums", "Services"]
);

/// Canonical Container row for one decoded file descriptor.
pub type FileRow = Common::Notice::Container<FileKind>;

use super::{
	Enumeration::EnumerationRow,
	Message::MessageRow,
	Service::ServiceRow,
};
