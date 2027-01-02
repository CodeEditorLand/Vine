//! # Vine::Server::Notification::Actions::Terminal::WindowCreateTerminal: `window.createTerminal`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: reads `handle` (default `""`) and `options`
//!   (defaults to `Parameter`), calls `Host.CreateTerminal(&Options)`, and on
//!   `Some` emits `sky://terminal/create` with `{ handle, id, name, pid }`
//!   (defaults: `id`/`pid` `0`, `name` from `options.name` or `"Terminal"`).
//! - Refuses a `CreateTerminal` returning `None`: logs a warning and returns
//!   without emitting (mechanism: `Let_Some` guard).
//!
//! ## Limits
//!
//! - Does not validate `options` or confirm the PTY is usable; it forwards the
//!   host's result.
//! - Does not reject missing numeric `id`/`pid`; they default to `0`.

/// Handle `window.createTerminal`.
///
/// Spawns a PTY via `VineHost::CreateTerminal`, then emits
/// `sky://terminal/create` with the provider-minted
/// `{ handle, id, name, pid }`. A `None` result logs a warning and returns
/// without emitting.
pub async fn Fn(Host: &dyn VineHost, Parameter: &Value) {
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

	dev_log!("grpc", "[WindowCreateTerminal] created id={} pid={}", ID, PID);

	Host.EmitToRenderer(
		"sky://terminal/create",
		json!({
			"handle": Handle,
			"id": ID,
			"name": V!(Result |> Key("name") |> Texted |> Or(Name.as_str()) |> Genic),
			"pid": PID,
		}),
	);
}

use serde_json::{Value, json};

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
