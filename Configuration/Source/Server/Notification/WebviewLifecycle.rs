//! Extension Host → `webview.setTitle` / `webview.setIconPath` /
//! `webview.setHtml` / `webview.postMessage` / `webview.updateView` /
//! `webview.viewState` / `webview.dispose` notifications.
//!
//! Wire-shape canonicalisation: SkyBridge listeners read named keys
//! (`Payload.viewID`, `Payload.html`, `Payload.message`). Cocoon's legacy
//! positional `[Handle, Value]` arrays are projected to named aliases here so
//! every producer shape lands on the same Sky channel. Mirrors the reshape
//! `Track/Effect/CreateEffectForRequest/Webview.rs` applies on the request
//! path.
//!
//! Suffix mapping: `setHtml` → `set-html` (kebab) to match the typed-RPC
//! channel; other suffixes pass through camelCase.

use serde_json::{Map, Value, json};

use crate::{Host::VineHost, dev_log};

/// Handles : → `webview.setTitle` / `webview.setIconPath` / `webview.setHtml` /
/// `webview.postMessage` / `webview.updateView` / `webview.viewState` /
/// `webview.dispose` notifications.  Wire-shape canonicalisation: SkyBridge
/// listeners read named keys (`Payload.viewID`, `Payload.html`,
/// `Payload.message`). Cocoon's legacy positional `[Handle, Value]` arrays are
/// projected to named aliases here so every producer shape lands on the same
/// Sky channel. Mirrors the reshape
/// `Track/Effect/CreateEffectForRequest/Webview.rs` applies on the request
/// path.  Suffix mapping: `setHtml` → `set-html` (kebab) to match the typed-RPC
/// channel; other suffixes pass through camelCase..
pub async fn Fn(Host:&dyn VineHost, MethodName:&str, Parameter:&Value) {
	let Some(RawSuffix) = MethodName.strip_prefix("webview.") else {
		dev_log!(
			"grpc",
			"warn: [WebviewLifecycle] refused a method without the webview. \
			 prefix: {}",
			MethodName
		);

		return;
	};

	if RawSuffix.is_empty() {
		return;
	}

	let Suffix = match RawSuffix {
		"setHtml" => "set-html",

		"postMessage" => "postMessage",

		Other => Other,
	};

	let EventName = format!("sky://webview/{}", Suffix);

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
									let Alias = match MethodName {
										"webview.setHtml" => "html",

										"webview.postMessage" => "message",

										"webview.registerView"
										| "webview.unregisterView" => "viewId",

										"webview.registerCustomEditor"
										| "webview.unregisterCustomEditor"
										| "webview.create" => "viewType",

										_ => "value",
									};

									Object.insert(
										Alias.to_string(),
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
					json!({ "method": MethodName, "handle": Parameter.clone() })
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
