//! Extension Host → `window.createTerminal` notification.
//! Spawns a PTY via `VineHost::CreateTerminal`, then emits
//! `sky://terminal/create` with the provider-minted `{ id, pid, name }`.

use serde_json::{Value, json};

use Factory::T;

use crate::{Host::VineHost, dev_log};

/// Handles : → `window.createTerminal` Spawns a PTY via
/// `VineHost::CreateTerminal`, then emits `sky://terminal/create` with the
/// provider-minted `{ id, pid, name }`..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	let Handle = T!(Owned(Parameter, "handle", ""));

	let Options =
		Parameter.get("options").cloned().unwrap_or_else(|| Parameter.clone());

	let Name = T!(Owned(Options, "name", "Terminal"));

	dev_log!("grpc", "[WindowCreateTerminal] handle={} name={}", Handle, Name);

	let Some(Result) = Host.CreateTerminal(&Options).await else {
		dev_log!(
			"grpc",
			"warn: [WindowCreateTerminal] CreateTerminal returned None"
		);

		return;
	};

	let ID = T!(Result |> Key("id") |> Numbered |> Or(0));

	let PID = T!(Result |> Key("pid") |> Numbered |> Or(0));

	let ResultName = T!(Owned(Result, "name", Name.as_str()));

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
