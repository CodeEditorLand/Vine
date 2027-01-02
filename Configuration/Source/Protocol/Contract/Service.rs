//! # Vine::Protocol::Contract::Service: one `ServiceDescriptorProto`
//!
//! ## Contract
//!
//! - `ContractService`: body of one decoded service with its name and methods
//!   in declaration order; `ServiceKind`/`ServiceRow` are the canonical
//!   Container row (`Common::Notice::Container<ServiceKind>`).
//!
//! ## Limits
//!
//! - A row shape only; `Protocol::Decode::Descriptor::Messages::ParseService::Fn` builds it.

/// Body of one `ServiceDescriptorProto` Container row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContractService {
	/// Service name.
	pub Name: String,

	/// Methods in declaration order.
	pub Methods: Vec<MethodRow>,
}

// Kind subject for one decoded service descriptor.
// Kind subject for one service row.
Common::Define_Container_Kind!(
	ServiceKind,
	"VineService",
	ContractService,
	Columns = ["Name", "Methods"]
);

/// Canonical Container row for one decoded service descriptor.
pub type ServiceRow = Common::Notice::Container<ServiceKind>;

use super::Method::MethodRow;
