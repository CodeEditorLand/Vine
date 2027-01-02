//! # Vine::Server::Notification::Actions::Language::RegisterLanguageProvider: `register_*` dispatcher
//!
//! ## Contract
//!
//! - `Fn(<Host>, <MethodName>, <Parameter>) -> bool`: strips `register_` and an
//!   optional `_provider` suffix to derive `<TypeName>`, reads `handle` as a
//!   `u32` (JSON number or numeric string) and `languageSelector` /
//!   `language_selector` (default `"*"`), then delegates to
//!   `VineHost::RegisterLanguageProvider` and returns its result.
//! - `MUST` return `false` without delegating when `<MethodName>` has no
//!   `register_` prefix or yields an empty `<TypeName>` (mechanism: early
//!   return).
//! - `MUST` return `false` when `handle` is missing, non-numeric, negative or
//!   above `u32::MAX` (mechanism: `match` on the JSON value).
//!
//! ## Limits
//!
//! - Whether `<TypeName>` is a recognised provider type is the embedder's
//!   decision, not this dispatcher's; the returned `bool` is the embedder's
//!   answer.
//! - Wire method names are matched literally: the `register_<verb>` and
//!   `register_<type>_provider` shapes only.

/// Handles a `register_*` / `register_*_provider` language-provider
/// notification.
///
/// Strips the `register_` prefix and an optional `_provider` suffix to derive
/// the provider type name, reads the session-scoped `handle` and the language
/// selector, logs the registration, and delegates to
/// `VineHost::RegisterLanguageProvider`. Returns `true` only when the embedder
/// recognised and inserted the provider type.
pub async fn Fn(
	Host: &dyn VineHost,

	MethodName: &str,

	Parameter: &Value,
) -> bool {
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

	let Handle = V!(Let_Some(Handle, Handle, {
		dev_log!(
			"provider-register",
			"warn: [ProviderRegister] refused method={} reason=handle is \
			 missing, non-numeric or above u32::MAX",
			MethodName
		);

		return false;
	}));

	dev_log!(
		"provider-register",
		"[ProviderRegister] method={} type={} handle={} lang={}",
		MethodName,
		TypeName,
		Handle,
		V!(Parameter |> Key("languageSelector") |> Texted)
			.or_else(|| V!(Parameter |> Key("language_selector") |> Texted))
			.unwrap_or("*")
	);

	Host.RegisterLanguageProvider(Handle, TypeName, Parameter)
}

use serde_json::Value;

use crate::{Host::VineHost::HostVineHost as VineHost, dev_log};
