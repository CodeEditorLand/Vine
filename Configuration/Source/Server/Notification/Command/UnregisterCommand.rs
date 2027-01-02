//! # Vine::Server::Notification::Actions::Command::UnregisterCommand: `unregisterCommand`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: reads `commandId` (default `""`); when
//!   non-empty flushes the registration barrier, removes the command from the
//!   embedder registry, logs, and emits `sky://command/unregister` with `{
//!   commandId, id }`.
//! - `MUST` flush queued registrations through `RegisterCommand::FlushBarrier`
//!   before the unregister event so barrier ordering is preserved.
//! - Refuses an empty or missing command id: returns without flushing,
//!   unregistering, or emitting (mechanism: `if CommandID.is_empty()`).
//!
//! ## Limits
//!
//! - Does not confirm the command existed; unregistering an unknown id is still
//!   forwarded to the host.
//! - Does not remove extension-side handlers; the embedder registry and Sky
//!   state are the only targets.

/// Handle `unregisterCommand`, removing a proxied `CommandHandler` from the
/// embedder's dispatch registry and notifying Sky on
/// `sky://command/unregister`.
///
/// Flushes queued registration first so the unregister cannot overtake it.
/// Subsequent `commands.executeCommand` calls no longer route to the
/// extension.
pub async fn Fn(Host: &dyn VineHost, Parameter: &Value) {
	let CommandID = V!(Parameter |> Key("commandId") |> Texted |> Or(""));

	if CommandID.is_empty() {
		return;
	}

	// A queued registration must be emitted before this unregister event.
	super::RegisterCommand::FlushBarrier::Fn();

	Host.UnregisterCommandInRegistry(CommandID);

	dev_log!("command-register", "[UnregisterCommand] id={}", CommandID);

	Host.EmitToRenderer(
		"sky://command/unregister",
		json!({ "commandId": CommandID, "id": CommandID }),
	);
}

use serde_json::{Value, json};

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
