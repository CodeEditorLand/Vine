//! # Vine::Server::Notification::UnregisterCommand: `unregisterCommand`
//!
//! ## What this is
//!
//! Handles `unregisterCommand`: flushes any queued registration barrier,
//! removes the proxied handler from the embedder registry and notifies Sky on
//! `sky://command/unregister` so workbench and Mountain stay in sync.
//!
//! ## What it refuses
//!
//! - An empty command id: returns without unregistering or emitting.

use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// Handles : → `unregisterCommand` Removes the proxied `CommandHandler` from
/// the embedder's dispatch registry so subsequent `commands.executeCommand` no
/// longer routes back to the extension. Also notifies Sky so the workbench
/// command-service view and Mountain's registry stay in sync when an extension
/// disposes a command..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {

	let CommandID = V!(Parameter |> Key("commandId") |> Texted |> Or(""));

	if CommandID.is_empty() {
		return;
	}

	// A queued registration must be emitted before this unregister event.
	super::RegisterCommand::FlushBarrier();

	Host.UnregisterCommandInRegistry(CommandID);

	dev_log!("command-register", "[UnregisterCommand] id={}", CommandID);

	Host.EmitToRenderer(
		"sky://command/unregister",

		json!({ "id": CommandID, "commandId": CommandID }),
	);
}
