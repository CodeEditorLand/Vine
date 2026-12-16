//! # Notification::RegisterSCMProvider: `register_scm_provider`
//!
//! ## What this is
//!
//! Extension Host `register_scm_provider`, with three best-effort and
//! independent side effects: the handle is recorded in the embedder's
//! `ProviderRegistration` table, `CreateSourceControl` mutates the SCM marker
//! state and emits `SkyEvent::SCMProviderAdded`, and a legacy
//! `sky://scm/register` renderer event covers code listening for the simpler
//! shape.
//!
//! ## Why it exists
//!
//! Cocoon's `SCMNamespace.ts` allocates a process-local sequential handle and
//! puts it on the wire; every later `register_scm_resource_group`,
//! `update_scm_group` and `unregister_scm_provider` references that same
//! handle. Preserving it verbatim is what keeps the marker maps keyed
//! consistently.
//!
//! ## What it refuses
//!
//! - A provider with no id: an empty `scmId` is logged and dropped before any
//!   side effect runs.
//! - An invented handle when one was sent: the DJB hash of `SCMID` is only the
//!   fallback for legacy callers that omit the field.
//!
//! Implementation detail: `BuildURLFromComponents` is read by `Fn` alone, so it
//! lives here rather than at its own address.

use serde_json::{Value, json};

use crate::{Host::VineHost, dev_log};

/// Rebuilds a full URL string from a VS Code `URIComponents` JSON object
/// (`{ scheme, authority, path, query, fragment }`). Returns `None` when
/// the scheme field is absent or empty.
fn BuildURLFromComponents(O:&serde_json::Map<String, Value>) -> Option<String> {
	let Scheme = (O).get("scheme").and_then(::serde_json::Value::as_str)?;

	if Scheme.is_empty() {
		return None;
	}

	let Authority = (O)
		.get("authority")
		.and_then(::serde_json::Value::as_str)
		.unwrap_or("");

	let Path =
		(O).get("path").and_then(::serde_json::Value::as_str).unwrap_or("");

	let Query =
		(O).get("query").and_then(::serde_json::Value::as_str).unwrap_or("");

	let Fragment =
		(O).get("fragment").and_then(::serde_json::Value::as_str).unwrap_or("");

	let mut URL = format!("{}://{}{}", Scheme, Authority, Path);

	if !Query.is_empty() {
		URL.push('?');

		URL.push_str(Query);
	}

	if !Fragment.is_empty() {
		URL.push('#');

		URL.push_str(Fragment);
	}

	Some(URL)
}

/// Handles : → `register_scm_provider`  Three side effects, all best-effort and
/// independent: 1. `VineHost::RegisterSCMInRegistry` records the handle in the
/// embedder's `ProviderRegistration` table so future handle-keyed dispatches
/// resolve. 2. `VineHost::CreateSourceControl` mutates the embedder's SCM
/// marker state and emits `SkyEvent::SCMProviderAdded`: the canonical path the
/// SCM view uses. 3. `Host.EmitToRenderer("sky://scm/register", ...)` covers
/// renderer code that listens for the legacy simpler event shape.  Handle
/// disambiguation: Cocoon's `SCMNamespace.ts` allocates a process-local
/// sequential handle and includes it on the wire. Subsequent
/// `register_scm_resource_group`, `update_scm_group`, and
/// `unregister_scm_provider` notifications reference the SAME sequential
/// handle. Falling back to a DJB hash of `SCMID` is only allowed when omits the
/// field (legacy callers)..
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	// Wire-shape: camelCase first (current Cocoon), snake_case fallback for
	// transitional compatibility when Mountain is ahead of Cocoon.
	let SCMID = Parameter
		.get("id")
		.or_else(|| Parameter.get("scmId"))
		.or_else(|| Parameter.get("scm_id"))
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string();

	let Label = (Parameter)
		.get("label")
		.and_then(::serde_json::Value::as_str)
		.unwrap_or(SCMID.as_str())
		.to_string();

	let ExtensionID = (Parameter)
		.get("extensionId")
		.or_else(|| (Parameter).get("extension_id"))
		.and_then(::serde_json::Value::as_str)
		.unwrap_or("")
		.to_string();

	let RootURI = Parameter
		.get("rootUri")
		.or_else(|| Parameter.get("root_uri"))
		.cloned()
		.unwrap_or(Value::Null);

	if SCMID.is_empty() {
		dev_log!(
			"provider-register",
			"[ProviderRegister] scm skip: missing scm_id"
		);

		return;
	}

	// Preserve Cocoon's sequential handle verbatim so all subsequent
	// resource-group / update notifications key under the same value.
	let Handle = Parameter
		.get("handle")
		.or_else(|| Parameter.get("scmHandle"))
		.or_else(|| Parameter.get("scm_handle"))
		.and_then(Value::as_u64)
		.map(|H| H as u32)
		.unwrap_or_else(|| {
			SCMID.as_bytes().iter().fold(0u32, |Acc, B| {
				Acc.wrapping_mul(31).wrapping_add(*B as u32)
			})
		});

	// Side effect 1 - register in provider table.
	Host.RegisterSCMInRegistry(Handle, &SCMID, &Label, &ExtensionID);

	// Reconstruct a full URL from a VS Code URIComponents object if needed.
	let RootURIString = match &RootURI {
		Value::String(S) => S.clone(),

		Value::Object(O) => {
			BuildURLFromComponents(O)
				.or_else(|| {
					O.get("external")
						.and_then(Value::as_str)
						.map(str::to_string)
				})
				.or_else(|| {
					O.get("path")
						.and_then(Value::as_str)
						.filter(|P| P.starts_with('/'))
						.map(|P| format!("file://{}", P))
				})
				.unwrap_or_else(|| "file:///".to_string())
		},

		_ => "file:///".to_string(),
	};

	// Field names must match `SourceControlManagement::DTO::Create::Struct`'s
	// camelCase wire shape. Including `handle` here makes
	// `MountainEnvironment::CreateSourceControl` key its marker maps under the
	// SAME handle that `register_scm_resource_group` and `update_scm_group`
	// reference.
	let CreateData = json!({
		"handle": Handle,
		"id": &SCMID,
		"label": &Label,
		"rootUri": RootURIString,
	});

	// Side effect 2 - SCM provider state + SkyEvent::SCMProviderAdded.
	Host.CreateSourceControl(CreateData).await;

	// Side effect 3 - legacy renderer channel.
	Host.EmitToRenderer(
		"sky://scm/register",
		json!({
			"scmId": &SCMID,
			"label": &Label,
			"rootUri": &RootURIString,
			"extensionId": &ExtensionID,
			"handle": Handle,
		}),
	);

	dev_log!(
		"grpc",
		"[SCM] register provider scmId={} label={} ext={} handle={}",
		SCMID,
		Label,
		ExtensionID,
		Handle
	);
}
