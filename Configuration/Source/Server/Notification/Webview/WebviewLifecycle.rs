//! # Vine::Server::Notification::Webview::WebviewLifecycle: `webview.*` canonicalisation
//!
//! ## Contract
//!
//! - `Fn(<Host>, <MethodName>, <Parameter>)`: strips the `webview.` prefix,
//!   maps `setHtml` to `set-html` and leaves other suffixes (including
//!   `postMessage`) as-is, canonicalises positional `[Handle, Value]` payloads
//!   to named-key objects, logs, and emits `sky://webview/<suffix>`.
//! - `MUST` reject a method without the `webview.` prefix: logs a warning and
//!   returns without emitting (mechanism: `strip_prefix` + `Let_Some` guard).
//! - Refuses an empty suffix after `webview.`: returns silently without
//!   emitting (mechanism: `if RawSuffix.is_empty()`).
//!
//! ## Limits
//!
//! - Does not enumerate accepted suffixes; any non-empty suffix after
//!   `webview.` is forwarded.
//! - Positional array projection covers only `setHtml` (`html`), `postMessage`
//!   (`message`), `registerView`/`unregisterView` (`viewId`),
//!   `registerCustomEditor`/`unregisterCustomEditor`/`create` (`viewType`, plus
//!   the third positional `title` for `create`), and falls back to `value`.
//! - Objects pass through unchanged; an array whose first element is an object
//!   is replaced by that object alone.
//! - A non-object parameter with no positional first element becomes `{ handle:
//!   Parameter, method: MethodName }`.
//! - Does not validate payload contents.

/// Handle `webview.setTitle`, `webview.setIconPath`, `webview.setHtml`,
/// `webview.postMessage`, `webview.updateView`, `webview.viewState`, and
/// `webview.dispose`.
///
/// SkyBridge listeners read named keys (`Payload.viewId`, `Payload.html`,
/// `Payload.message`); Cocoon's positional `[Handle, Value]` arrays are
/// projected to named aliases here so every producer shape lands on the same
/// Sky channel. Mirrors the reshape `Mountain`'s
/// `Track/Effect/CreateEffectForRequest/Webview/CreateEffect.rs` applies on the
/// request path. Suffix mapping: `setHtml` becomes `set-html` (kebab) to match
/// the typed-RPC channel; other suffixes pass through as received.
pub async fn Fn(Host:&dyn VineHost, MethodName:&str, Parameter:&Value) {

	let RawSuffix =
		V!(Let_Some(MethodName.strip_prefix("webview."), RawSuffix, {
			dev_log!(
				"grpc",

				"warn: [WebviewLifecycle] refused a method without the \
				 webview. prefix: {}",
				MethodName
			);

			return;
		}));

	if RawSuffix.is_empty() {
		return;
	}

	let EventName = format!(
		"sky://webview/{}",

		(match RawSuffix {
			"setHtml" => "set-html",

			"postMessage" => "postMessage",

			Other => Other,
		})
	);

	// Canonicalise positional [Handle, Value] arrays to named-key objects.
	let CanonicalPayload:Value = match Parameter.is_object() {
		true => Parameter.clone(),

		false => {
			match Parameter.get(0) {
				Some(First) => {
					match First.is_object() {
						true => First.clone(),

						false => {
							let mut Object = Map::new();

							Object.insert(
								"method".to_string(),

								Value::String(MethodName.to_string()),
							);

							Object.insert("handle".to_string(), First.clone());

							Object
								.insert("args".to_string(), Parameter.clone());

							match Parameter.get(1) {
								Some(Second) => {
									Object.insert(
										(match MethodName {
											"webview.setHtml" => "html",

											"webview.postMessage" => "message",

											"webview.registerView"
											| "webview.unregisterView" => "viewId",

											"webview.registerCustomEditor"
											| "webview.unregisterCustomEditor"
											| "webview.create" => "viewType",

											_ => "value",
										})
										.to_string(),

										Second.clone(),
									);

									match MethodName == "webview.create" {
										true => {
											match Parameter.get(2) {
												Some(Third) => {
													Object.insert(
														"title".to_string(),

														Third.clone(),
													);
												},

												None => {},
											}
										},

										false => {},
									}
								},

								None => {},
							}

							Value::Object(Object)
						},
					}
				},

				None => {
					json!({ "handle": Parameter.clone(), "method": MethodName })
				},
			}
		},
	};

	dev_log!(
		"grpc",

		"[WebviewLifecycle] emit {} handle={:?}",

		EventName,

		CanonicalPayload.get("handle")
	);

	Host.EmitToRenderer(&EventName, CanonicalPayload);
}

use serde_json::{Map, Value, json};

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
