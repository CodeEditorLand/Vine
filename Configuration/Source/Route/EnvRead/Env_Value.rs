//! # Vine::Route::Environment::EnvRead::Env_Value: trimmed environment value
//!
//! ## Contract
//!
//! - `Fn(Name, Fallback) -> String`: reads one environment value, trimmed, or
//!   `Fallback` when absent or empty.
//!
//! ## Limits
//!
//! - Does not distinguish absent from empty.

/// Reads one environment value, trimmed, or `Fallback` when absent or empty.
pub(super) fn Fn(Name: &str, Fallback: &str) -> String {
	match Hosted::Environment::Read::String(Name) {
		Some(Value) if !Value.trim().is_empty() => Value.trim().to_string(),

		_ => Fallback.to_string(),
	}
}
