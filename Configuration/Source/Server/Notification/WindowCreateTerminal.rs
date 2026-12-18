//! # Vine::Server::Notification::WindowCreateTerminal: `window.createTerminal`
//!
//! ## What this is
//!
//! Handles `window.createTerminal`: spawns a PTY via `Host.CreateTerminal` and
//! emits `sky://terminal/create` with the provider-minted `{ handle, id, pid,
//! name }`.
//!
//! ## What it refuses
//!
//! - A `CreateTerminal` returning `None`: logs a warning and returns without
//!   emitting.

use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// Handles : → `window.createTerminal` Spawns a PTY via
/// `VineHost::CreateTerminal`, then emits `sky://terminal/create` with the
/// provider-minted `{ id, pid, name }`..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	let Handle = V!(Parameter |> Key("handle") |> Texted |> Or("") |> Genic);

	let Options =
		V!(Parameter |> Key("options") |> Clone |> Or(Parameter.clone()));

	let Name = V!(Options |> Key("name") |> Texted |> Or("Terminal") |> Genic);

	dev_log!("grpc", "[WindowCreateTerminal] handle={} name={}", Handle, Name);

	let Result = V!(Let_Some(Host.CreateTerminal(&Options).await, Result, {
		dev_log!(
			"grpc",
			"warn: [WindowCreateTerminal] CreateTerminal returned None"
		);

		return;
	}));

	let ID = V!(Result |> Key("id") |> Numbered |> Or(0));

	let PID = V!(Result |> Key("pid") |> Numbered |> Or(0));

	let ResultName =
		V!(Result |> Key("name") |> Texted |> Or(Name.as_str()) |> Genic);

	dev_log!("grpc", "[WindowCreateTerminal] created id={} pid={}", ID, PID);

	Host.EmitToRenderer(
		"sky://terminal/create",
		json!({
			"handle": Handle,
			"id": ID,
			"pid": PID,
			"name": ResultName,
		}),
	);
}
