//! # Vine::Protocol::Contract::File: one `FileDescriptorProto`
//!
//! ## Contract
//!
//! - `Struct`: body of one decoded file with its name, package, syntax,
//!   top-level messages, enums and services; `FileKind`/`FileRow` are the
//!   canonical Container row.
//!
//! ## Limits
//!
//! - A row shape only; `Decode::Descriptor::ParseFile::Fn` builds it.

/// Body of one `FileDescriptorProto` Container row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContractFile {
	/// File name as the compiler recorded it.
	pub Name:String,

	/// Protobuf package, e.g. `Vine`.
	pub Package:String,

	/// Syntax declaration, e.g. `proto3`.
	pub Syntax:String,

	/// Top-level messages in declaration order.
	pub Messages:Vec<MessageRow>,

	/// Top-level enums in declaration order.
	pub Enums:Vec<EnumerationRow>,

	/// Services declared in this file.
	pub Services:Vec<ServiceRow>,
}

/// Kind subject for one decoded file descriptor.
Carrier::Define_Container_Kind!(FileKind, "VineFile", ContractFile, Columns = ["Name", "Package", "Syntax", "Messages", "Enums", "Services"]);

/// Canonical Container row for one decoded file descriptor.
pub type FileRow = Carrier::Container<FileKind>;

use Common::Notice::Carrier;
use super::{Enumeration::EnumerationRow, Message::MessageRow, Service::ServiceRow};
