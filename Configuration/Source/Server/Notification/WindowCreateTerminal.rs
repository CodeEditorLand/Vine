//! Extension Host → `window.createTerminal` notification.
//! Spawns a PTY via `VineHost::CreateTerminal`, then emits
//! `sky://terminal/create` with the provider-minted `{ id, pid, name }`.

use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// Handles : → `window.createTerminal` Spawns a PTY via
/// `VineHost::CreateTerminal`, then emits `sky://terminal/create` with the
/// provider-minted `{ id, pid, name }`..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	let Handle = V!(Owned(Parameter, "handle", ""));

	let Options =
		V!(Parameter |> Key("options") |> Clone |> Or(Parameter.clone()));

	let Name = V!(Owned(Options, "name", "Terminal"));

	dev_log!("grpc", "[WindowCreateTerminal] handle={} name={}", Handle, Name);

	let Some(Result) = Host.CreateTerminal(&Options).await else {
		dev_log!(
			"grpc",
			"warn: [WindowCreateTerminal] CreateTerminal returned None"
		);

		return;
	};

	let ID = V!(Numbered(Result, "id", 0));

	let PID = V!(Numbered(Result, "pid", 0));

	let ResultName = V!(Owned(Result, "name", Name.as_str()));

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
