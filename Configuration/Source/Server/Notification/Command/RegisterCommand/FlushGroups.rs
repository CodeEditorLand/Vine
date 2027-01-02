//! # Vine::Server::Notification::Actions::Command::RegisterCommand::FlushGroups: emit a batch
//!
//! ## Contract
//!
//! - `Fn(<Groups>)`: emits and drains every owner's queued descriptors as one
//!   `sky://command/register` batch per owner.
//!
//! ## Limits
//!
//! - Emits one batch per owner; does not merge owners.

/// Emits and drains every owner's queued descriptors as one
/// `sky://command/register` batch per owner.
pub(super) fn Fn(
	Groups: &mut Vec<(usize, Arc<dyn RendererEmitter>, Vec<Value>)>,
) {
	for (_, Emitter, Descriptors) in Groups.drain(..) {
		let Count = Descriptors.len();

		Emitter
			.Emit("sky://command/register", json!({ "commands": Descriptors }));

		dev_log!("commands", "[RegisterCommand] batch={}", Count);
	}
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{
	Host::RendererEmitter::HostRendererEmitter as RendererEmitter,
	dev_log,
};
