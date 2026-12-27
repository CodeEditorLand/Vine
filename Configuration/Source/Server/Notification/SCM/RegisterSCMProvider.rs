//! # Vine::Server::Notification::SCM::RegisterSCMProvider: `register_scm_provider`
//!
//! ## Contract
//!
//! - `Fn(<Host>, <Parameter>)`: reads `id` / `scmId` / `scm_id` (first
//!   non-empty text); returns without any side effect when it is empty.
//!   Otherwise resolves the handle from `handle` / `scmHandle` / `scm_handle`
//!   or a `SCMID`-derived fallback hash, reconstructs `rootUri` from `rootUri`
//!   / `root_uri`, carries the optional `parentHandle`, `iconPath` and
//!   `inputBoxDocumentUri` (`inputBoxDocumentURI` alias) fields, and runs three
//!   side effects: registers the provider via `RegisterSCMInRegistry`, awaits
//!   `CreateSourceControl`, and emits `sky://scm/register`.
//! - `MUST` preserve a handle sent on the wire verbatim, falling back to the
//!   hash only when the field is absent or not a valid handle (mechanism:
//!   `Option::unwrap_or_else`).
//! - `MUST NOT` run any side effect when `<SCMID>` is empty (mechanism: early
//!   return after the log).
//!
//! ## Limits
//!
//! - All three side effects are best-effort and independent; the embedder may
//!   discard the registry insert or SCM state update silently.
//! - `rootUri` falls back to `file:///` when the value is not a string, an
//!   object with a scheme, an `external` string, or an absolute `path`.
//!
//! Because: Cocoon allocates a process-local sequential handle and puts it on
//! the wire; every later `register_scm_resource_group`, `update_scm_group` and
//! `unregister_scm_provider` references that handle, so marker maps stay keyed
//! consistently only if it is preserved.
//!
//! Implementation detail: `BuildURLFromComponents` is read by `Fn` alone, so
//! it lives here rather than at its own address.

#[path = "RegisterSCMProvider/BuildURLFromComponents.rs"]
pub mod BuildURLFromComponents;

/// Handles `register_scm_provider` with three best-effort, independent side
/// effects: registers the provider via `RegisterSCMInRegistry`, awaits
/// `CreateSourceControl`, and emits `sky://scm/register`.
///
/// Preserves the wire handle verbatim and falls back to a `SCMID`-derived
/// hash only when the handle field is absent or invalid. Returns early, after
/// a log line, when `<SCMID>` is empty.
pub async fn Fn(Host:&dyn VineHost, Parameter:&Value) {
	// Wire-shape: camelCase first (current Cocoon), snake_case fallback for
	// transitional compatibility when Mountain is ahead of Cocoon.
	let SCMID = V!(Alias3_Owned(Parameter, "id", "scmId", "scm_id", ""));

	let Label =
		V!(Parameter |> Key("label") |> Texted |> Or(SCMID.as_str()) |> Genic);

	let ExtensionID =
		V!(Alias_Owned(Parameter, "extensionId", "extension_id", ""));

	let RootURI = V!(Alias_Valued(
		Parameter,
		"rootUri",
		"root_uri",
		::serde_json::Value::Null
	));

	let IconPath = Parameter.get("iconPath").cloned().unwrap_or(Value::Null);

	let InputBoxDocumentURI = Parameter
		.get("inputBoxDocumentUri")
		.or_else(|| Parameter.get("inputBoxDocumentURI"))
		.cloned()
		.unwrap_or(Value::Null);

	let ParentHandle = Parameter
		.get("parentHandle")
		.or_else(|| Parameter.get("parent_handle"))
		.and_then(Value::as_u64)
		.and_then(|Handle| u32::try_from(Handle).ok());

	if SCMID.is_empty() {
		dev_log!(
			"provider-register",
			"[ProviderRegister] scm skip: missing scm_id"
		);

		return;
	}

	// Preserve Cocoon's sequential handle verbatim so all subsequent
	// resource-group / update notifications key under the same value.
	let Handle =
		V!(Alias3_Handle(Parameter, "handle", "scmHandle", "scm_handle"))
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
			BuildURLFromComponents::Fn(O)
				.or_else(|| {
					O.get("external")
						.and_then(Value::as_str)
						.map(str::to_string)
				})
				.or_else(|| {
					O.get("path")
						.and_then(Value::as_str)
						.filter(|P| P.starts_with('/'))
						.map(Hosted::URL::File::Fn)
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
		"iconPath": &IconPath,
		"inputBoxDocumentUri": &InputBoxDocumentURI,
		"label": &Label,
		"parentHandle": ParentHandle,
		"rootUri": RootURIString,
	});

	// Side effect 2 - SCM provider state + SkyEvent::SCMProviderAdded.
	Host.CreateSourceControl(CreateData).await;

	// Side effect 3 - renderer channel `sky://scm/register` (read by the Sky
	// SCM shim).
	Host.EmitToRenderer(
		"sky://scm/register",
		json!({
			"extensionId": &ExtensionID,
			"handle": Handle,
			"iconPath": &IconPath,
			"inputBoxDocumentUri": &InputBoxDocumentURI,
			"label": &Label,
			"parentHandle": ParentHandle,
			"rootUri": &RootURIString,
			"scmId": &SCMID,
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

use serde_json::{Value, json};

use crate::{Host::VineHost::Trait as VineHost, dev_log};
