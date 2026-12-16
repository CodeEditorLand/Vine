//! Extension Host → `register_*` / `register_*_provider` notification
//! dispatcher.
//!
//! Handles all 46+ language-feature provider registration wire methods that
//! Cocoon's vscode-API shim emits. Strips the `register_` prefix and optional
//! `_provider` suffix from the method name to derive a normalised `TypeName`,
//! logs the registration, then delegates to
//! `VineHost::RegisterLanguageProvider` which maps `TypeName` to the embedder's
//! internal provider-type enum and inserts a `ProviderRegistrationDTO`. Returns
//! `true` if the type was recognised.
//!
//! Wire-method naming uses snake_case with two trailing shapes:
//! - plain verbs:           `register_rename`, `register_debug_adapter`
//! - `_provider` suffix:    `register_hover_provider`,
//!   `register_code_lens_provider`

use FactoryMacro::T;
use serde_json::Value;

use crate::{Host::VineHost, dev_log};

/// Handles : → `register_*` / `register_*_provider` notification dispatcher.
/// Handles all 46+ language-feature provider registration wire methods that
/// Cocoon's vscode-API shim emits. Strips the `register_` prefix and optional
/// `_provider` suffix from the method name to derive a normalised `TypeName`,
/// logs the registration, then delegates to
/// `VineHost::RegisterLanguageProvider` which maps `TypeName` to the embedder's
/// internal provider-type enum and inserts a `ProviderRegistrationDTO`. Returns
/// `true` if the type was recognised.  Wire-method naming uses snake_case with
/// two trailing shapes:: plain verbs:           `register_rename`,
/// `register_debug_adapter`: `_provider` suffix:    `register_hover_provider`,
/// `register_code_lens_provider`.
pub async fn Fn(Host:&dyn VineHost, MethodName:&str, Parameter:&Value) -> bool {
	let TypeName = MethodName
		.strip_prefix("register_")
		.map(|S| S.strip_suffix("_provider").unwrap_or(S))
		.unwrap_or("");

	if TypeName.is_empty() {
		dev_log!(
			"provider-register",
			"warn: [ProviderRegister] refused method={} reason=not a \
			 register_ method",
			MethodName
		);

		return false;
	}

	// A handle is a session-scoped u32. A value above u32::MAX, a negative
	// number, a non-numeric value or a missing field is a refusal, not zero.
	let Handle = match Parameter.get("handle") {
		Some(Value::Number(Number)) => {
			Number.as_u64().and_then(|Value| u32::try_from(Value).ok())
		},

		Some(Value::String(Text)) => {
			Text.parse::<u64>().ok().and_then(|Value| u32::try_from(Value).ok())
		},

		_ => None,
	};

	let Some(Handle) = Handle else {
		dev_log!(
			"provider-register",
			"warn: [ProviderRegister] refused method={} reason=handle is \
			 missing, non-numeric or above u32::MAX",
			MethodName
		);

		return false;
	};

	let Selector = T!(Parameter |> Key("languageSelector") |> Texted)
		.or_else(|| T!(Parameter |> Key("language_selector") |> Texted))
		.unwrap_or("*");

	dev_log!(
		"provider-register",
		"[ProviderRegister] method={} type={} handle={} lang={}",
		MethodName,
		TypeName,
		Handle,
		Selector
	);

	Host.RegisterLanguageProvider(Handle, TypeName, Parameter)
}
