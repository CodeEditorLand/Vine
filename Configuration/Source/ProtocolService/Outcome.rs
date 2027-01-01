//! # Vine::ProtocolService::Outcome: provider-model outcome
//!
//! ## Contract
//!
//! - `Fn(Provider, Surface) -> String`: `""` for `Discard`, `Relay:<Surface>`
//!   for `Relay`, `Native:<Surface>` for `Native`, `Passthrough:<Surface>`
//!   otherwise.
//!
//! ## Limits
//!
//! - A pure mapping; no provider has a concrete implementation in this tree.

/// Provider-model outcome for one surface, matching the replay model.
pub fn Fn(Provider: &str, Surface: &str) -> String {
	match Provider {
		"Discard" => String::new(),

		"Relay" => format!("Relay:{}", Surface),

		"Native" => format!("Native:{}", Surface),

		_ => format!("Passthrough:{}", Surface),
	}
}
